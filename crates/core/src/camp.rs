//! `start_camp.ron`: the small camp a new survival world starts in — its blocks laid out
//! on a grid, swapped by biome, what its chest holds, the notes and journal lines found
//! there, and the hint toward a place worth a walk. The server finds it a flat, dry spot
//! near the spawn point (see `server::start_camp`).

use crate::content::{Block, BlockId, Item, ItemId, Registry};
use crate::id::Identifier;
use crate::messages::Messages;
use crate::pack::{PackError, PackSet, last_file};
use serde::Deserialize;
use std::collections::BTreeMap;
use std::path::Path;

/// Ground left as generated (plants cleared above it).
const GROUND: char = '.';
/// Where the player wakes, standing.
const WAKE: char = '@';
/// Not part of the camp: the terrain there is not looked at.
const OUTSIDE: char = ' ';

#[derive(Debug, Clone, Deserialize)]
#[serde(rename = "StartCamp", deny_unknown_fields)]
struct CampDef {
    /// Rows from north to south, columns from west to east.
    layout: Vec<String>,
    blocks: BTreeMap<char, Identifier>,
    #[serde(default)]
    by_biome: BTreeMap<Identifier, BTreeMap<char, Identifier>>,
    #[serde(default)]
    chest: Vec<(Identifier, u16)>,
    #[serde(default)]
    notes: Vec<Identifier>,
    #[serde(default)]
    journal: Vec<Identifier>,
    #[serde(default)]
    hint: Option<HintDef>,
    search_radius: u16,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename = "Hint", deny_unknown_fields)]
struct HintDef {
    item: Identifier,
    message: Identifier,
    /// Ores of the deposits worth pointing at, the nearest first.
    ores: Vec<Identifier>,
    radius: u16,
}

/// One cell of the camp's grid.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CampCell {
    Ground,
    Wake,
    Block(char),
}

/// The note in the chest pointing at the nearest deposit of these ores.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CampHint {
    pub item: ItemId,
    pub message: Identifier,
    pub ores: Vec<BlockId>,
    pub radius: i32,
}

/// `start_camp.ron`, resolved.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct StartCamp {
    /// `(dx, dz, cell)` from the north-west corner.
    pub cells: Vec<(i32, i32, CampCell)>,
    pub blocks: BTreeMap<char, BlockId>,
    pub by_biome: BTreeMap<Identifier, BTreeMap<char, BlockId>>,
    pub wake: (i32, i32),
    /// The cell of the chest the supplies go in, and of the tent.
    pub chest: Option<(i32, i32)>,
    pub tent: Option<(i32, i32)>,
    pub supplies: Vec<(ItemId, u16)>,
    /// Notes put in the chest (the item of each is its signer's seal).
    pub notes: Vec<(Identifier, ItemId)>,
    /// Lines written in the journal on waking.
    pub journal: Vec<Identifier>,
    pub hint: Option<CampHint>,
    pub search_radius: i32,
}

impl StartCamp {
    /// The block of `cell` in `biome`.
    pub fn block(&self, cell: char, biome: &Identifier) -> Option<BlockId> {
        let swapped = self.by_biome.get(biome).and_then(|swaps| swaps.get(&cell));
        swapped.or_else(|| self.blocks.get(&cell)).copied()
    }
}

/// What the camp may name.
pub(crate) struct CampSources<'a> {
    pub blocks: &'a Registry<BlockId, Block>,
    pub items: &'a Registry<ItemId, Item>,
    pub messages: &'a Messages,
}

pub(crate) fn load_camp(
    packs: &PackSet,
    known: &CampSources<'_>,
    errors: &mut Vec<PackError>,
) -> Option<StartCamp> {
    let (def, path) = last_file::<CampDef>(packs, "start_camp.ron", errors)?;
    let fail = |errors: &mut Vec<PackError>, message: String| {
        errors.push(PackError::invalid(&path, message));
    };
    let blocks = resolve_blocks(&def.blocks, known.blocks, &path, errors);
    let by_biome = (def.by_biome.iter())
        .map(|(biome, swaps)| {
            let swaps = resolve_blocks(swaps, known.blocks, &path, errors);
            (biome.clone(), swaps)
        })
        .collect();
    let cells = cells(&def.layout);
    let wakes: Vec<(i32, i32)> = (cells.iter())
        .filter(|(_, _, cell)| *cell == CampCell::Wake)
        .map(|&(x, z, _)| (x, z))
        .collect();
    let [wake] = wakes[..] else {
        fail(errors, format!("the layout needs one `{WAKE}` exactly"));
        return None;
    };
    if let Some(ch) = (cells.iter()).find_map(|(_, _, cell)| match cell {
        CampCell::Block(ch) if !blocks.contains_key(ch) => Some(*ch),
        _ => None,
    }) {
        fail(errors, format!("`{ch}` of the layout is in no `blocks`"));
        return None;
    }
    let find = |is: &dyn Fn(&Block) -> bool| {
        cells.iter().find_map(|&(x, z, cell)| match cell {
            CampCell::Block(ch) => blocks
                .get(&ch)
                .and_then(|&b| known.blocks.get(b))
                .filter(|b| is(b))
                .map(|_| (x, z)),
            _ => None,
        })
    };
    let chest = find(&|b| b.container.is_some());
    let tent = find(&|b| b.sleeping_spot.is_some());
    let supplies = (def.chest.iter())
        .filter_map(|(id, count)| {
            let item = known.items.key(id);
            if item.is_none() {
                fail(errors, format!("unknown item `{id}`"));
            }
            Some((item?, (*count).max(1)))
        })
        .collect();
    let notes = (def.notes.iter())
        .filter_map(|id| {
            let seal = known.messages.seal(id);
            if seal.is_none() {
                fail(errors, format!("note `{id}`: unknown or unsigned message"));
            }
            Some((id.clone(), seal?))
        })
        .collect();
    let journal = (def.journal.iter())
        .filter(|id| {
            let found = known.messages.get(id).is_some();
            if !found {
                fail(errors, format!("unknown message `{id}`"));
            }
            found
        })
        .cloned()
        .collect();
    let hint = def
        .hint
        .and_then(|hint| resolve_hint(hint, known, &path, errors));
    Some(StartCamp {
        cells,
        blocks,
        by_biome,
        wake,
        chest,
        tent,
        supplies,
        notes,
        journal,
        hint,
        search_radius: i32::from(def.search_radius),
    })
}

fn cells(layout: &[String]) -> Vec<(i32, i32, CampCell)> {
    let rows = layout.iter().enumerate();
    rows.flat_map(|(z, row)| {
        row.chars().enumerate().filter_map(move |(x, ch)| {
            let cell = match ch {
                OUTSIDE => return None,
                GROUND => CampCell::Ground,
                WAKE => CampCell::Wake,
                other => CampCell::Block(other),
            };
            Some((x as i32, z as i32, cell))
        })
    })
    .collect()
}

fn resolve_blocks(
    names: &BTreeMap<char, Identifier>,
    blocks: &Registry<BlockId, Block>,
    path: &Path,
    errors: &mut Vec<PackError>,
) -> BTreeMap<char, BlockId> {
    (names.iter())
        .filter_map(|(&ch, id)| {
            let block = blocks.key(id);
            if block.is_none() {
                errors.push(PackError::invalid(path, format!("unknown block `{id}`")));
            }
            Some((ch, block?))
        })
        .collect()
}

fn resolve_hint(
    hint: HintDef,
    known: &CampSources<'_>,
    path: &Path,
    errors: &mut Vec<PackError>,
) -> Option<CampHint> {
    let item = known.items.key(&hint.item);
    let note = item
        .and_then(|i| known.items.get(i))
        .is_some_and(|i| i.utility.note);
    let message = known.messages.get(&hint.message).is_some();
    let ores: Vec<BlockId> = (hint.ores.iter())
        .filter_map(|id| known.blocks.key(id))
        .collect();
    if !note || !message || ores.len() != hint.ores.len() {
        let text = "hint: its item must be a note, its message and ores known";
        errors.push(PackError::invalid(path, text));
        return None;
    }
    Some(CampHint {
        item: item?,
        message: hint.message,
        ores,
        radius: i32::from(hint.radius),
    })
}

#[cfg(test)]
#[allow(clippy::unwrap_used)]
mod tests {
    use crate::content::Content;
    use crate::pack::PackSet;
    use std::path::Path;

    #[test]
    fn the_base_camp_has_a_tent_a_chest_and_its_supplies() {
        let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../assets/packs");
        let packs = PackSet::discover(&dir, &mut Vec::new());
        let (content, errors) = Content::load(&packs, &PackSet::default());
        let ours: Vec<_> = (errors.iter())
            .filter(|e| e.to_string().contains("start_camp"))
            .collect();
        assert!(ours.is_empty(), "{ours:#?}");
        let camp = content.camp.unwrap();
        assert_eq!(camp.wake, (2, 4));
        assert_eq!((camp.tent, camp.chest), (Some((1, 0)), Some((3, 0))));
        let bread = content.items.key(&"strata:bread".parse().unwrap()).unwrap();
        assert!(camp.supplies.contains(&(bread, 4)));
        assert_eq!(camp.notes.len(), 2);
        assert!(camp.hint.is_some());
        let taiga = "strata:taiga".parse().unwrap();
        let fir = content.blocks.key(&"strata:fir_log".parse().unwrap());
        assert_eq!(camp.block('L', &taiga), fir);
        let plains = "strata:plains".parse().unwrap();
        let oak = content.blocks.key(&"strata:oak_log".parse().unwrap());
        assert_eq!(camp.block('L', &plains), oak);
    }
}
