//! Reading `minds/`, `mind_changes/` and `perception.ron`.

use super::{Behavior, Being, Bonds, Brick, Mind, MindChange, MindDef, Perception};
use crate::content::EntityTypeId;
use crate::id::Identifier;
use crate::pack::{PackError, PackSet, Ranked, last_file};
use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};
use std::sync::Arc;

/// A mind as the packs leave it, and the file it began in.
pub(crate) struct MindSource {
    pub def: MindDef,
    pub source: PathBuf,
}

/// The species, for what minds say of them.
pub(crate) struct Kinds<'a> {
    pub species: BTreeMap<&'a Identifier, EntityTypeId>,
    /// The mind of each species that has one.
    pub minds: BTreeMap<EntityTypeId, &'a Identifier>,
    pub projectiles: BTreeSet<&'a Identifier>,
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
    for Ranked { rank, id, entry } in packs.ranked::<MindDef>("minds", errors) {
        let mut def = entry.value;
        if let Some(mistake) = mistake(&def) {
            errors.push(PackError::invalid(&entry.source, mistake));
            continue;
        }
        keep_right(&mut def.behaviors, &entry.source, errors);
        let source = entry.source;
        minds.insert(id, (rank, MindSource { def, source }));
    }
    for change in packs.ranked::<MindChange>("mind_changes", errors) {
        let Ranked { rank, entry, .. } = change;
        let mut change = entry.value;
        keep_right(&mut change.set, &entry.source, errors);
        for id in &change.minds {
            match minds.get_mut(id) {
                Some((written, mind)) if *written <= rank => {
                    alter(&mut mind.def, &change, (id, &entry.source), errors);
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
    def: &mut MindDef,
    change: &MindChange,
    (id, source): (&Identifier, &Path),
    errors: &mut Vec<PackError>,
) {
    for name in &change.remove {
        if def.behaviors.remove(name).is_none() {
            let message = format!("cannot remove `{name}`: no such behavior in mind `{id}`");
            errors.push(PackError::invalid(source, message));
        }
    }
    let set = change.set.iter();
    def.behaviors
        .extend(set.map(|(name, behavior)| (name.clone(), behavior.clone())));
}

/// The mind `id` for the species `kind`.
pub(crate) fn mind_of(
    kind: EntityTypeId,
    id: &Identifier,
    minds: &BTreeMap<Identifier, MindSource>,
    kinds: &Kinds<'_>,
    errors: &mut Vec<PackError>,
) -> Option<Arc<Mind>> {
    let MindSource { def, source } = minds.get(id)?;
    let mut mind = Mind {
        senses: def.senses,
        grudge: def.grudge,
        rally: def.rally,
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
            feel(&mut mind, being, bond, (minds, kinds), source, errors);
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
    for (name, behavior) in &def.behaviors {
        if let Brick::Shoot(shot) = &behavior.does
            && !kinds.projectiles.contains(&shot.projectile)
        {
            let unknown = &shot.projectile;
            let message = format!("behavior `{name}`: unknown projectile `{unknown}`");
            errors.push(PackError::invalid(source, message));
            continue;
        }
        mind.behaviors.push((name.clone(), behavior.clone()));
    }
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
    source: &Path,
    errors: &mut Vec<PackError>,
) {
    let (found, name) = match being {
        Being::Player => return mind.player.join(bond),
        Being::Species(id) => (
            kinds.species.get(id).copied().into_iter().collect(),
            format!("species `{id}`"),
        ),
        Being::Group(id) => (members(id, minds, kinds), format!("group `{id}`")),
    };
    if found.is_empty() {
        errors.push(PackError::invalid(source, format!("unknown {name}")));
    }
    for kind in found {
        mind.others.entry(kind).or_default().join(bond);
    }
}
