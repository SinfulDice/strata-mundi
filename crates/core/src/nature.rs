//! What a species is made of (`nature` in `entities/<name>.ron`): the harm it fears or
//! shrugs off, the effects that do nothing to it, and where it is at its strongest.

use crate::id::Identifier;
use crate::pack::{PackError, PackSet};
use crate::survival::Inflict;
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;

const MAX_SHARE: f32 = 4.0;

/// The physical element, that of any kind of harm that names no other.
pub fn physical() -> Identifier {
    Identifier::builtin("strata", "physical")
}

/// `elements/<name>.ron`: physical harm, or one of the eight schools of magic.
#[derive(Debug, Clone, Default, PartialEq, Deserialize)]
#[serde(rename = "Element", deny_unknown_fields)]
pub struct ElementDef {
    /// The stat (`item_stats/`, in percent) that lessens all harm of this element.
    #[serde(default)]
    pub resistance: Option<Identifier>,
}

#[derive(Debug, Clone, Default, PartialEq, Deserialize)]
#[serde(rename = "Nature", default, deny_unknown_fields)]
pub struct Nature {
    /// Share of the harm it takes, by element: 1.5 for a weakness, 0.5 for a resistance,
    /// 0 when nothing of it hurts.
    pub elements: BTreeMap<Identifier, f32>,
    /// The same for one kind of harm (`damage_types/`); it then counts alone.
    pub kinds: BTreeMap<Identifier, f32>,
    /// Status effects that never take hold of it.
    pub unaffected: BTreeSet<Identifier>,
    /// What its own blows and its bursting leave on who they hurt.
    pub inflicts: Vec<Inflict>,
    pub home: Option<Home>,
}

/// Where a species lives: in any of these places it hits harder.
#[derive(Debug, Clone, Default, PartialEq, Deserialize)]
#[serde(rename = "Home", default, deny_unknown_fields)]
pub struct Home {
    pub biomes: BTreeSet<Identifier>,
    /// Natural caves.
    pub caves: bool,
    /// With some of its body in a liquid.
    pub water: bool,
    /// Multiplies its blows, its shots and its bursting there.
    pub damage: f32,
}

/// What decides of the share taken: what there is to learn about a species.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
pub enum Trait {
    Element(Identifier),
    Kind(Identifier),
}

impl Trait {
    /// The key of its name.
    pub fn translation_key(&self) -> String {
        match self {
            Self::Element(id) => id.translation_key("element"),
            Self::Kind(id) => id.translation_key("damage"),
        }
    }
}

/// Something a player found out by striking.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
pub struct Insight {
    pub species: Identifier,
    pub about: Trait,
}

impl Nature {
    /// The share of a harm it takes, and what says so if it is not an ordinary one.
    pub fn answer(&self, kind: &Identifier, element: &Identifier) -> (f32, Option<Trait>) {
        let special = (self.kinds.get(kind))
            .map(|&share| (share, Trait::Kind(kind.clone())))
            .or_else(|| {
                let share = *self.elements.get(element)?;
                Some((share, Trait::Element(element.clone())))
            })
            .filter(|&(share, _)| share != 1.0);
        special.map_or((1.0, None), |(share, about)| (share, Some(about)))
    }
}

/// The names a nature may use.
pub(crate) struct NatureNames {
    elements: BTreeSet<Identifier>,
    kinds: BTreeSet<Identifier>,
    effects: BTreeSet<Identifier>,
    biomes: BTreeSet<Identifier>,
}

impl NatureNames {
    pub fn of(packs: &PackSet) -> Self {
        let names = |category| crate::advancement::pack_names(packs, category);
        Self {
            elements: names("elements"),
            kinds: names("damage_types"),
            effects: names("status_effects"),
            biomes: names("biomes"),
        }
    }

    /// Without what is wrong in it.
    pub fn checked(
        &self,
        mut nature: Nature,
        source: &Path,
        errors: &mut Vec<PackError>,
    ) -> Nature {
        let mut wrong = |message: String| {
            errors.push(PackError::invalid(source, format!("nature: {message}")));
        };
        let mut known = |what: &str, names: &BTreeSet<Identifier>, id: &Identifier| {
            let known = names.contains(id);
            if !known {
                wrong(format!("unknown {what} `{id}`"));
            }
            known
        };
        (nature.elements).retain(|id, _| known("element", &self.elements, id));
        (nature.kinds).retain(|id, _| known("damage", &self.kinds, id));
        (nature.unaffected).retain(|id| known("status effect", &self.effects, id));
        (nature.inflicts).retain(|inflict| known("status effect", &self.effects, &inflict.effect));
        if let Some(home) = &mut nature.home {
            (home.biomes).retain(|id| known("biome", &self.biomes, id));
        }
        let is_share = |share: &f32| (0.0..=MAX_SHARE).contains(share);
        for shares in [&mut nature.elements, &mut nature.kinds] {
            if !shares.values().all(is_share) {
                wrong(format!("shares between 0 and {MAX_SHARE}"));
                shares.retain(|_, share| is_share(share));
            }
        }
        if !nature.inflicts.iter().all(Inflict::is_right) {
            wrong("inflicts: chance in percent, seconds and strength above 0".to_owned());
            nature.inflicts.retain(Inflict::is_right);
        }
        if (nature.home.as_ref()).is_some_and(|home| !is_share(&home.damage) || home.damage < 1.0) {
            wrong(format!("home: damage between 1 and {MAX_SHARE}"));
            nature.home = None;
        }
        nature
    }
}

#[cfg(test)]
#[allow(clippy::unwrap_used)]
#[path = "nature_tests.rs"]
mod tests;
