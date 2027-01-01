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
    /// What a block of the life inside (furniture, chests) counts for, by its category.
    pub blocks: BTreeMap<Identifier, f32>,
    /// What a block of the walls counts for, by its category.
    #[serde(default)]
    pub walls: BTreeMap<Identifier, f32>,
    /// All the walls around together count for this at most: a dark and empty building is
    /// no home, and may be built to bring monsters.
    #[serde(default)]
    pub walls_at_most: f32,
    /// Blocks counted for so much, whatever their category and their light.
    #[serde(default)]
    pub named: BTreeMap<Identifier, f32>,
}

/// What a block tells of who lives there.
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct Sign {
    pub weight: f32,
    /// Of a wall: they count up to `walls_at_most` together.
    pub wall: bool,
    /// Someone laid it, for sure enough: a wall, furniture, a chest, a furnace
    /// even lit; not a mere light, which nature has too.
    pub built: bool,
}

impl RefugeDef {
    fn is_right(&self) -> bool {
        (8.0..=64.0).contains(&self.reach)
            && (0.1..=10_000.0).contains(&self.enough)
            && (1..=15).contains(&self.bright)
            && (self.blocks.values())
                .chain(self.walls.values())
                .chain(self.named.values())
                .chain([&self.light, &self.walls_at_most])
                .all(|weight| (0.0..=1000.0).contains(weight))
    }

    fn sign(&self, id: &Identifier, block: &Block) -> Sign {
        let of = |weights: &BTreeMap<Identifier, f32>| {
            let category = block.category.as_ref();
            category.and_then(|category| weights.get(category)).copied()
        };
        let life = |weight| Sign {
            weight,
            wall: false,
            built: false,
        };
        let shines =
            block.light_emission >= self.bright && block.fluid.is_none() && block.fire.is_none();
        let wall = || Sign {
            weight: of(&self.walls).unwrap_or(0.0),
            wall: true,
            built: false,
        };
        let sign = (self.named.get(id).copied().map(life))
            .or_else(|| shines.then(|| life(self.light)))
            .or_else(|| of(&self.blocks).map(life))
            .unwrap_or_else(wall);
        Sign {
            built: sign.weight > 0.0 && (!shines || of(&self.blocks).is_some()),
            ..sign
        }
    }
}

/// `refuge.ron` with the sign of every block; the default knows no home.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Refuge {
    pub reach: f32,
    pub enough: f32,
    pub walls_at_most: f32,
    pub(super) signs: Vec<Sign>,
}

impl Refuge {
    pub fn sign(&self, block: BlockId) -> Sign {
        let sign = self.signs.get(usize::from(block.0));
        sign.copied().unwrap_or_default()
    }

    /// How calm signs make a place, 0 to 1: each its weight and how far it is.
    pub fn calm(&self, signs: impl Iterator<Item = (Sign, f32)>) -> f32 {
        if self.enough <= 0.0 {
            return 0.0;
        }
        let (mut life, mut walls) = (0.0, 0.0);
        for (sign, away) in signs {
            let sum = if sign.wall { &mut walls } else { &mut life };
            *sum += sign.weight * (1.0 - away / self.reach).max(0.0);
        }
        ((life + walls.min(self.walls_at_most)) / self.enough).min(1.0)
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
    /// Share of the groups that look first in the rooms someone built around the player, with
    /// a floor and a ceiling: a dark and empty one brings some, whatever the caves around.
    /// None in a world where the wild is no more dangerous than the rest.
    #[serde(default)]
    pub built: f32,
}

impl Wild {
    pub(super) fn is_right(self) -> bool {
        (0.0..=self.even).contains(&self.near)
            && (0.01..=1.0).contains(&self.even)
            && (0.0..=1.0).contains(&self.built)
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
    let named = def.named.keys().filter(|name| blocks.key(name).is_none());
    for name in named {
        errors.push(PackError::invalid(&path, format!("no block `{name}`")));
    }
    let categories = def.blocks.keys().chain(def.walls.keys());
    for category in categories.filter(|category| !known(category)) {
        let message = format!("no block of category `{category}`");
        errors.push(PackError::invalid(&path, message));
    }
    Refuge {
        reach: def.reach,
        enough: def.enough,
        walls_at_most: def.walls_at_most,
        signs: (blocks.iter())
            .map(|(_, id, block)| def.sign(id, block))
            .collect(),
    }
}
