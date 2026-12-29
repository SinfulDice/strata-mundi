//! Creatures one raises (`livestock/<name>.ron`): what they eat, their young, their coat,
//! their milk. Any species may have any of these; the server does the rest without
//! knowing which one it is.

mod describe;
mod load;
mod strain;
#[cfg(test)]
#[allow(clippy::unwrap_used)]
mod tests;

pub(crate) use load::{LivestockSources, load_livestock};
pub use strain::{Gifts, Hide, Hides, Traits};

use crate::companion::CompanionDef;
use crate::content::{EntityTypeId, ItemId, RigId};
use crate::id::Identifier;
use crate::rng::Rng;
use std::collections::{BTreeMap, BTreeSet};

/// Livestock by species.
pub type Herds = BTreeMap<EntityTypeId, Livestock>;

/// Times in ticks.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Livestock {
    /// Eaten from the hand or off the ground.
    pub eats: BTreeSet<ItemId>,
    pub young: Option<Young>,
    pub breeding: Option<Breeding>,
    pub coat: Option<Coat>,
    pub milk: Option<Milk>,
    pub lays: Option<Lays>,
    pub taming: Option<Taming>,
    /// It may be led and tied (`leashes/`).
    pub leashable: bool,
    pub hides: Option<Hides>,
    pub traits: Option<Traits>,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Young {
    /// Its own proportions; it takes the model of its species once grown up.
    pub rig: Option<RigId>,
    /// Its size over that of its species, born then just before it is grown up.
    pub scale: (f32, f32),
    pub grows: u32,
    /// Share of the time left that a meal saves.
    pub meal: f32,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Breeding {
    /// How long a fed one looks for a mate.
    pub ready: u32,
    /// Before it breeds again.
    pub rests: u32,
    /// A mate is looked for no farther, in blocks.
    pub within: f64,
    /// No birth once there are `most` of its species within `around` blocks.
    pub most: u32,
    pub around: f64,
    pub xp: (u32, u32),
}

/// A fleece: a model over that of the creature, in the colour of a dye.
#[derive(Debug, Clone, PartialEq)]
pub struct Coat {
    pub rig: Identifier,
    pub young_rig: Option<Identifier>,
    /// In the order of the dyes; a creature keeps the index of its own.
    pub colors: Vec<CoatColor>,
    /// The kind of tool that takes it off, and how much it gives.
    pub tool: Identifier,
    pub count: (u16, u16),
    /// The young of two colours when a recipe mixes their dyes.
    pub(crate) mixes: BTreeMap<(u8, u8), u8>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct CoatColor {
    pub dye: Identifier,
    /// The item that dyes a live one.
    pub dye_item: ItemId,
    pub color: [u8; 3],
    pub gives: ItemId,
    /// How often it is born so in the wild, over the sum of all.
    pub natural: u32,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Milk {
    /// The empty container, and the full one.
    pub takes: ItemId,
    pub gives: ItemId,
    pub every: u32,
}

/// Left where it stands, by those grown up, from time to time.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Lays {
    pub item: ItemId,
    pub count: (u16, u16),
    pub every: (u32, u32),
}

/// How a wild one takes an owner.
#[derive(Debug, Clone, PartialEq)]
pub struct Taming {
    /// What wins it over, from the hand.
    pub eats: BTreeSet<ItemId>,
    /// How many meals it takes, at least and at most: each creature has its number.
    pub meals: (u16, u16),
    /// A model worn once tamed.
    pub rig: Option<Identifier>,
    /// Told with a right click, it stays where it is.
    pub sits: bool,
    /// Health it gets back from a meal, once tamed.
    pub heals: f32,
    /// Tamed, it goes along with its owner and takes orders.
    pub companion: Option<CompanionDef>,
}

impl Young {
    /// Its size when `left` ticks remain, in few steps: each one is a change of its box.
    pub fn scale_with(&self, left: u32) -> f32 {
        const STEPS: f32 = 4.0;
        let lived = 1.0 - left as f32 / self.grows.max(1) as f32;
        let part = (lived.clamp(0.0, 1.0) * STEPS).floor() / STEPS;
        self.scale.0 + (self.scale.1 - self.scale.0) * part
    }
}

impl Coat {
    pub fn color_of(&self, dye: &Identifier) -> Option<u8> {
        self.index(|color| color.dye == *dye)
    }

    /// The colour an item dyes it.
    pub fn dyed_by(&self, item: ItemId) -> Option<u8> {
        self.index(|color| color.dye_item == item)
    }

    fn index(&self, found: impl Fn(&CoatColor) -> bool) -> Option<u8> {
        let index = self.colors.iter().position(found)?;
        u8::try_from(index).ok()
    }

    pub fn get(&self, color: u8) -> Option<&CoatColor> {
        self.colors.get(usize::from(color))
    }

    /// The colour of one born in the wild.
    pub fn natural(&self, rng: &mut Rng) -> u8 {
        let all: u64 = self.colors.iter().map(|c| u64::from(c.natural)).sum();
        let mut drawn = rng.next_u64().checked_rem(all).unwrap_or(0);
        let found = self.colors.iter().position(|color| {
            let weight = u64::from(color.natural);
            let found = drawn < weight;
            drawn = drawn.saturating_sub(weight);
            found
        });
        found
            .and_then(|index| u8::try_from(index).ok())
            .unwrap_or(0)
    }

    /// The colour of a young: that its parents' dyes make together, or one of theirs.
    pub fn inherited(&self, (a, b): (u8, u8), rng: &mut Rng) -> u8 {
        let mixed = self.mixes.get(&(a.min(b), a.max(b))).copied();
        mixed.unwrap_or(if rng.next_u64().is_multiple_of(2) {
            a
        } else {
            b
        })
    }
}
