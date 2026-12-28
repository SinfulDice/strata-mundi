//! Leashes (`leashes/<name>.ron`): what an animal is led by, or tied to a post with. Which
//! ones can be is said in `livestock/` (`leashable`).

use crate::content::{Block, BlockId, ItemId, ItemTags, Registry, TextureId, TextureLibrary};
use crate::crafting::Names;
use crate::id::Identifier;
use crate::pack::{PackError, PackSet, Sourced};
use serde::Deserialize;
use std::collections::{BTreeMap, BTreeSet};

/// Distances in blocks.
#[derive(Debug, Clone, Deserialize)]
#[serde(rename = "Leash", deny_unknown_fields)]
struct LeashDef {
    item: Identifier,
    /// Farther than this from who holds it, the animal walks to them.
    slack: f64,
    /// Taut there: it pulls.
    length: f64,
    /// It comes off there.
    breaks: f64,
    /// The blocks it is tied to, by the tag of their items.
    ties_to: Identifier,
    texture: Identifier,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Leash {
    pub slack: f64,
    pub length: f64,
    pub breaks: f64,
    pub posts: BTreeSet<BlockId>,
    pub texture: TextureId,
}

pub type Leashes = BTreeMap<ItemId, Leash>;

pub(crate) fn load_leashes(
    packs: &PackSet,
    (names, blocks): (&Names<'_>, &Registry<BlockId, Block>),
    textures: &TextureLibrary,
    errors: &mut Vec<PackError>,
) -> Leashes {
    let mut found = Leashes::new();
    for (_, Sourced { value, source }) in packs.layered::<LeashDef>("leashes", errors) {
        let mut wrong = |message: String| errors.push(PackError::invalid(&source, message));
        let ordered = 1.0 <= value.slack
            && value.slack < value.length
            && value.length < value.breaks
            && value.breaks <= 32.0;
        if !ordered {
            wrong("1 <= slack < length < breaks <= 32".to_owned());
            continue;
        }
        let Some(item) = names.items.key(&value.item) else {
            wrong(format!("unknown item `{}`", value.item));
            continue;
        };
        let texture = textures.layer(&value.texture).unwrap_or_else(|| {
            wrong(format!("unknown texture `{}`", value.texture));
            TextureId::MISSING
        });
        if names.tags.get(&value.ties_to).is_none() {
            wrong(format!("unknown tag `{}`", value.ties_to));
        }
        let leash = Leash {
            slack: value.slack,
            length: value.length,
            breaks: value.breaks,
            posts: posts(&value.ties_to, names.tags, (names, blocks)),
            texture,
        };
        found.insert(item, leash);
    }
    found
}

/// Every variant of the blocks whose items have the tag.
fn posts(
    tag: &Identifier,
    tags: &ItemTags,
    (names, blocks): (&Names<'_>, &Registry<BlockId, Block>),
) -> BTreeSet<BlockId> {
    let tagged: BTreeSet<BlockId> = (tags.get(tag).unwrap_or_default().iter())
        .filter_map(|&item| blocks.key(names.items.identifier(item)?))
        .collect();
    (blocks.iter())
        .filter(|(id, _, block)| tagged.contains(id) || tagged.contains(&block.family(*id)))
        .map(|(id, _, _)| id)
        .collect()
}
