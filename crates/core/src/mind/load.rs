//! Reading `minds/`, `mind_changes/` and `perception.ron`.

use super::{Behavior, Being, Bonds, Brick, Mind, MindChange, MindDef, Perception};
use crate::content::{Block, BlockId, EntityTypeId, Registry};
use crate::id::Identifier;
use crate::pack::{PackError, PackSet, Ranked, last_file};
use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};
use std::sync::Arc;

/// A mind as the packs leave it, the file it began in and that of each behaviour.
pub(crate) struct MindSource {
    pub def: MindDef,
    pub source: PathBuf,
    written: BTreeMap<String, PathBuf>,
}

/// The species, for what minds say of them.
pub(crate) struct Kinds<'a> {
    pub species: BTreeMap<&'a Identifier, EntityTypeId>,
    /// The mind of each species that has one.
    pub minds: BTreeMap<EntityTypeId, &'a Identifier>,
    pub projectiles: BTreeSet<&'a Identifier>,
    pub blocks: &'a Registry<BlockId, Block>,
    pub effects: BTreeSet<Identifier>,
}

pub(crate) fn load_perception(packs: &PackSet, errors: &mut Vec<PackError>) -> Perception {
    let Some((rules, path)) = last_file::<Perception>(packs, "perception.ron", errors) else {
        return Perception::default();
    };
    if rules.is_right() {
        return rules;
    }
    let message = "crouched between 0 and 1, lit from 1 to 15, noises from 0 to 64 blocks";
    errors.push(PackError::invalid(&path, message));
    Perception::default()
}

/// Every mind, each with the changes of the packs from its own on.
pub(crate) fn load_minds(
    packs: &PackSet,
    errors: &mut Vec<PackError>,
) -> BTreeMap<Identifier, MindSource> {
    let mut minds = BTreeMap::new();
    let check = |_: &Identifier, def: &MindDef| match mistake(def) {
        Some(mistake) => Err(mistake.to_owned()),
        None => Ok(()),
    };
    for Ranked { rank, id, entry } in packs.ranked_checked::<MindDef>("minds", check, errors) {
        let mut def = entry.value;
        keep_right(&mut def.behaviors, &entry.source, errors);
        let source = entry.source;
        let names = def.behaviors.keys();
        let written = names.map(|name| (name.clone(), source.clone())).collect();
        let mind = MindSource {
            def,
            source,
            written,
        };
        minds.insert(id, (rank, mind));
    }
    for change in packs.ranked::<MindChange>("mind_changes", errors) {
        let Ranked { rank, entry, .. } = change;
        let mut change = entry.value;
        keep_right(&mut change.set, &entry.source, errors);
        for id in &change.minds {
            match minds.get_mut(id) {
                Some((written, mind)) if *written <= rank => {
                    alter(mind, &change, (id, &entry.source), errors);
                }
                // Written anew by a later pack.
                Some(_) => {}
                None => {
                    let message = format!("unknown mind `{id}`");
                    errors.push(PackError::invalid(&entry.source, message));
                }
            }
        }
    }
    (minds.into_iter())
        .map(|(id, (_, mind))| (id, mind))
        .collect()
}

fn mistake(def: &MindDef) -> Option<&'static str> {
    let within = |value: f64, most: f64| (0.0..=most).contains(&value);
    def.senses.mistake().or_else(|| {
        (!within(f64::from(def.grudge), 600.0) || !within(def.rally, 64.0))
            .then_some("grudge from 0 to 600 seconds, rally from 0 to 64 blocks")
    })
}

/// A behaviour written wrong is left out; the others stay.
fn keep_right(
    behaviors: &mut BTreeMap<String, Behavior>,
    source: &Path,
    errors: &mut Vec<PackError>,
) {
    behaviors.retain(|name, behavior| {
        let mistake = behavior.mistake();
        errors
            .extend(mistake.map(|mistake| {
                PackError::invalid(source, format!("behavior `{name}`: {mistake}"))
            }));
        mistake.is_none()
    });
}

fn alter(
    mind: &mut MindSource,
    change: &MindChange,
    (id, source): (&Identifier, &Path),
    errors: &mut Vec<PackError>,
) {
    for name in &change.remove {
        if mind.def.behaviors.remove(name).is_none() {
            let message = format!("cannot remove `{name}`: no such behavior in mind `{id}`");
            errors.push(PackError::invalid(source, message));
        }
    }
    for (name, behavior) in &change.set {
        (mind.def.behaviors).insert(name.clone(), behavior.clone());
        mind.written.insert(name.clone(), source.to_owned());
    }
}

/// What minds name that does not exist, told once whatever the species that have them.
pub(crate) fn check_names(
    minds: &BTreeMap<Identifier, MindSource>,
    kinds: &Kinds<'_>,
    errors: &mut Vec<PackError>,
) {
    for MindSource {
        def,
        source,
        written,
    } in minds.values()
    {
        for being in def.enemies.iter().chain(&def.prey).chain(&def.fears) {
            let unknown = match being {
                Being::Species(id) if !kinds.species.contains_key(id) => format!("species `{id}`"),
                Being::Group(id) if members(id, minds, kinds).is_empty() => format!("group `{id}`"),
                _ => continue,
            };
            errors.push(PackError::invalid(source, format!("unknown {unknown}")));
        }
        for (name, behavior) in &def.behaviors {
            if let Some(unknown) = unknown_in(&behavior.does, kinds) {
                let message = format!("behavior `{name}`: {unknown}");
                let source = written.get(name).unwrap_or(source);
                errors.push(PackError::invalid(source, message));
            }
        }
    }
}

fn unknown_in(brick: &Brick, kinds: &Kinds<'_>) -> Option<String> {
    match brick {
        Brick::Shoot(shot) if !kinds.projectiles.contains(&shot.projectile) => {
            Some(format!("unknown projectile `{}`", shot.projectile))
        }
        Brick::Bless(bless) if !kinds.effects.contains(&bless.effect) => {
            Some(format!("unknown status effect `{}`", bless.effect))
        }
        Brick::Eat { blocks, .. } => (blocks.iter())
            .flat_map(|(eaten, left)| [eaten, left])
            .find(|id| kinds.blocks.key(id).is_none())
            .map(|id| format!("unknown block `{id}`")),
        _ => None,
    }
}

/// `behavior`, its blocks found.
fn ready(behavior: &Behavior, kinds: &Kinds<'_>) -> Behavior {
    let mut behavior = behavior.clone();
    if let Brick::Eat { blocks, menu, .. } = &mut behavior.does {
        *menu = (blocks.iter())
            .filter_map(|(eaten, left)| Some((kinds.blocks.key(eaten)?, kinds.blocks.key(left)?)))
            .collect();
    }
    behavior
}

/// The mind `id` for the species `kind`, without what it names that does not exist.
pub(crate) fn mind_of(
    kind: EntityTypeId,
    id: &Identifier,
    minds: &BTreeMap<Identifier, MindSource>,
    kinds: &Kinds<'_>,
) -> Option<Arc<Mind>> {
    let MindSource { def, .. } = minds.get(id)?;
    let mut mind = Mind {
        senses: def.senses,
        grudge: def.grudge,
        rally: def.rally,
        feuds: def.feuds,
        sated: def.sated.clamp(0.0, 86_400.0),
        behaviors: Vec::new(),
        player: Bonds::default(),
        others: BTreeMap::new(),
    };
    let feelings = [
        (
            &def.enemies,
            Bonds {
                enemy: true,
                ..Bonds::default()
            },
        ),
        (
            &def.prey,
            Bonds {
                prey: true,
                ..Bonds::default()
            },
        ),
        (
            &def.fears,
            Bonds {
                fear: true,
                ..Bonds::default()
            },
        ),
    ];
    for (beings, bond) in feelings {
        for being in beings {
            feel(&mut mind, being, bond, (minds, kinds));
        }
    }
    let kin = Bonds {
        kin: true,
        ..Bonds::default()
    };
    mind.others.entry(kind).or_default().join(kin);
    for group in &def.groups {
        for other in members(group, minds, kinds) {
            mind.others.entry(other).or_default().join(kin);
        }
    }
    let known = |(_, behavior): &(&String, &Behavior)| unknown_in(&behavior.does, kinds).is_none();
    mind.behaviors = (def.behaviors.iter().filter(known))
        .map(|(name, behavior)| (name.clone(), ready(behavior, kinds)))
        .collect();
    Some(Arc::new(mind))
}

fn members(
    group: &Identifier,
    minds: &BTreeMap<Identifier, MindSource>,
    kinds: &Kinds<'_>,
) -> Vec<EntityTypeId> {
    let belongs =
        |mind: &Identifier| (minds.get(mind)).is_some_and(|mind| mind.def.groups.contains(group));
    (kinds.minds.iter())
        .filter(|(_, mind)| belongs(mind))
        .map(|(&kind, _)| kind)
        .collect()
}

fn feel(
    mind: &mut Mind,
    being: &Being,
    bond: Bonds,
    (minds, kinds): (&BTreeMap<Identifier, MindSource>, &Kinds<'_>),
) {
    let found = match being {
        Being::Player => return mind.player.join(bond),
        Being::Species(id) => kinds.species.get(id).copied().into_iter().collect(),
        Being::Group(id) => members(id, minds, kinds),
    };
    for kind in found {
        mind.others.entry(kind).or_default().join(bond);
    }
}
