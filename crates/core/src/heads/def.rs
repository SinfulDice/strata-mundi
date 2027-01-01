//! What packs say about heads: `heads.ron` for all, `head` in `entities/` for one.

use crate::id::Identifier;
use crate::pack::{PackError, PackSet, last_file};
use serde::Deserialize;

/// `heads.ron`: what holds for every species that says nothing else.
#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(rename = "Heads", deny_unknown_fields, default)]
pub struct HeadRules {
    /// Chance for a grown creature to leave its head, 0 to 1.
    pub chance: f64,
    /// Blocks across or up, whichever is the larger, once placed.
    pub size: f32,
    /// How much larger than the head it hides when worn.
    pub worn: f32,
    pub hardness: f32,
    pub sound: Option<Identifier>,
    pub category: Option<Identifier>,
}

impl Default for HeadRules {
    fn default() -> Self {
        Self {
            chance: 0.02,
            size: 0.5,
            worn: 1.15,
            hardness: 1.0,
            sound: None,
            category: None,
        }
    }
}

impl HeadRules {
    pub(super) fn load(packs: &PackSet, errors: &mut Vec<PackError>) -> Self {
        let Some((rules, path)) = last_file::<Self>(packs, "heads.ron", errors) else {
            return Self::default();
        };
        let right = (0.0..=1.0).contains(&rules.chance)
            && (0.1..=1.0).contains(&rules.size)
            && (0.5..=3.0).contains(&rules.worn)
            && rules.hardness.is_finite();
        if right {
            return rules;
        }
        let message = "chance from 0 to 1, size from 0.1 to 1, worn from 0.5 to 3";
        errors.push(PackError::invalid(&path, message));
        Self::default()
    }
}

/// `head` of a species: every creature has one without writing anything.
#[derive(Debug, Clone, PartialEq, Default, Deserialize)]
#[serde(rename = "Head", deny_unknown_fields, default)]
pub struct HeadDef {
    /// Instead of that of `heads.ron`.
    pub chance: Option<f64>,
    /// Part of the distance at which its kind notices who wears it, taken off: 0 to 0.9.
    pub disguise: f64,
    /// The bone of its model it is made from, with all it carries; the one its helmet
    /// would go on if left out.
    pub bone: Option<String>,
    /// Instead of that of `heads.ron`.
    pub size: Option<f32>,
}

impl HeadDef {
    pub(super) fn mistake(&self) -> Option<&'static str> {
        let right = self
            .chance
            .is_none_or(|chance| (0.0..=1.0).contains(&chance))
            && (0.0..=0.9).contains(&self.disguise)
            && self.size.is_none_or(|size| (0.1..=1.0).contains(&size));
        (!right).then_some("head: chance from 0 to 1, disguise from 0 to 0.9, size from 0.1 to 1")
    }
}
