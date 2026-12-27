//! Lights and buildings keep monsters away (`refuge.ron`): what counts as a sign that
//! someone lives there, and how much rarer a category is around it (`Wild`).

use crate::content::{Block, BlockId, Registry};
use crate::id::Identifier;
use crate::pack::{PackError, PackSet, last_file};
use serde::Deserialize;
use std::collections::BTreeMap;

/// `refuge.ron`. Only blocks of land someone changed count: the lava and the crystals of a
/// cave make no home.
#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(rename = "Refuge", deny_unknown_fields)]
pub struct RefugeDef {
    /// Blocks from which a sign counts for nothing, less and less up to there.
    pub reach: f32,
    /// All the signs around together that make a place as calm as can be.
    pub enough: f32,
    /// What a block shining with at least `bright` counts for (no liquid, no fire).
    pub light: f32,
    pub bright: u8,
    /// What a block counts for, by its category.
    pub blocks: BTreeMap<Identifier, f32>,
}

impl RefugeDef {
    fn is_right(&self) -> bool {
        (8.0..=64.0).contains(&self.reach)
            && (0.1..=10_000.0).contains(&self.enough)
            && (1..=15).contains(&self.bright)
            && (self.blocks.values().chain([&self.light])).all(|w| (0.0..=1000.0).contains(w))
    }

    fn weight(&self, block: &Block) -> f32 {
        let named = block.category.as_ref();
        let own = named.and_then(|category| self.blocks.get(category));
        let shines =
            block.light_emission >= self.bright && block.fluid.is_none() && block.fire.is_none();
        own.copied()
            .unwrap_or(0.0)
            .max(if shines { self.light } else { 0.0 })
    }
}

/// `refuge.ron` with the weight of every block; the default knows no home.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Refuge {
    pub reach: f32,
    pub enough: f32,
    pub(super) weights: Vec<f32>,
}

impl Refuge {
    pub fn weight(&self, block: BlockId) -> f32 {
        (self.weights.get(usize::from(block.0)))
            .copied()
            .unwrap_or(0.0)
    }

    /// How calm signs make a place, 0 to 1: each its weight and how far it is.
    pub fn calm(&self, signs: impl Iterator<Item = (f32, f32)>) -> f32 {
        if self.enough <= 0.0 {
            return 0.0;
        }
        let felt = signs.map(|(weight, away)| weight * (1.0 - away / self.reach).max(0.0));
        (felt.sum::<f32>() / self.enough).min(1.0)
    }
}

/// How the monsters of a category follow the calm of a place, in shares of what the
/// category allows far from everything.
#[derive(Debug, Clone, Copy, PartialEq, Deserialize)]
#[serde(rename = "Wild", deny_unknown_fields)]
pub struct Wild {
    /// Among lights and buildings.
    pub near: f32,
    /// Everywhere, in a world where the wild is no more dangerous than the rest.
    pub even: f32,
}

impl Wild {
    pub(super) fn is_right(self) -> bool {
        (0.0..=self.even).contains(&self.near) && (0.01..=1.0).contains(&self.even)
    }

    /// The share at a place of this calm. `danger` is the world option: 0 the same
    /// everywhere, 1 as the packs say, more where nobody lives beyond.
    pub fn share(self, calm: f32, danger: f32) -> f32 {
        let full = 1.0 - (1.0 - self.near) * calm;
        let above = if full > self.even {
            danger
        } else {
            danger.min(1.0)
        };
        self.even + (full - self.even) * above
    }
}

pub(super) fn load_refuge(
    packs: &PackSet,
    blocks: &Registry<BlockId, Block>,
    errors: &mut Vec<PackError>,
) -> Refuge {
    let Some((def, path)) = last_file::<RefugeDef>(packs, "refuge.ron", errors) else {
        return Refuge::default();
    };
    if !def.is_right() {
        let message = "reach from 8 to 64 blocks, enough from 0.1 to 10000, bright from 1 to \
                       15, weights from 0 to 1000";
        errors.push(PackError::invalid(&path, message));
        return Refuge::default();
    }
    let known = |category: &Identifier| {
        (blocks.iter()).any(|(_, _, block)| block.category.as_ref() == Some(category))
    };
    for category in def.blocks.keys().filter(|category| !known(category)) {
        let message = format!("no block of category `{category}`");
        errors.push(PackError::invalid(&path, message));
    }
    Refuge {
        reach: def.reach,
        enough: def.enough,
        weights: (blocks.iter())
            .map(|(_, _, block)| def.weight(block))
            .collect(),
    }
}
