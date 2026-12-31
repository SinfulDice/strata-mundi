//! Which creatures appear, where, when and how many (`creature_spawns/`,
//! `spawn_categories/` and `refuge.ron`). The server draws from it; nothing about a species is in the code.

mod load;
mod refuge;
#[cfg(test)]
mod tests;

pub use refuge::{Refuge, Sign, Wild};

pub(crate) use load::{SpawnSources, load_spawning};

use crate::content::{BlockId, EntityTypeId, ItemId};
use crate::id::Identifier;
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

/// Farthest from the first of a group the others appear, in blocks: a herd holds within the
/// reach of `Gather`, and only the columns next to its own must be loaded.
pub const MAX_SPREAD: u16 = 11;
pub const MAX_GROUP: u16 = 8;
/// Farthest from the player anything appears, in blocks.
pub const MAX_AWAY: f64 = 160.0;

/// `spawn_categories/<name>.ron`: creatures counted together.
#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(rename = "SpawnCategory", deny_unknown_fields)]
pub struct SpawnCategory {
    /// The most there are around the player. Fewer when the setting « Most creatures » is
    /// under the limits of all the categories together.
    pub limit: u32,
    /// None appear in a world without monsters, nor around who arrives or sleeps.
    #[serde(default)]
    pub monsters: bool,
    /// Seconds between two searches of a place for a group; 0: only on new land.
    #[serde(default)]
    pub every: f32,
    /// With that many around, no more appear but on new land (the limit, if not said).
    #[serde(default)]
    pub refill: Option<u32>,
    /// Chance that a column of land nobody has seen or changed holds a group, 0 to 1.
    #[serde(default)]
    pub settles: f32,
    /// Fewer around lights and buildings; without it, as many everywhere.
    #[serde(default)]
    pub wild: Option<Wild>,
    /// Share of what may be there that stays, at most, on the other side of a roof from the
    /// player: those of the caves leave room to those of the surface, and the reverse. One
    /// too many only goes away when another finds a place on the player's side; where there
    /// is none, the other side may have them all. Needs `vanishes`. Without it, where they
    /// are does not matter.
    #[serde(default)]
    pub apart: Option<f32>,
    /// How they go away; without it they stay for good, and are saved with their land.
    #[serde(default)]
    pub vanishes: Option<Vanishing>,
}

/// World option: whether monsters break down the doors before who they hunt.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
pub enum MonsterDoors {
    /// Where the wild is more dangerous than usual.
    #[default]
    Hard,
    Never,
    Always,
}

/// Those with a name, an owner or marked `strata:persistent` never vanish.
#[derive(Debug, Clone, Copy, PartialEq, Deserialize)]
#[serde(rename = "Vanishing", deny_unknown_fields)]
pub struct Vanishing {
    /// Farther than this from the player, in blocks, one goes sooner or later…
    pub from: f64,
    /// … in so many seconds on average.
    pub after: f32,
    /// Farther than this, at once.
    pub beyond: f64,
    /// Seconds on average for one that could no longer appear where it is (the light, the
    /// hour), at any distance it could appear at. Without it, that does not matter.
    #[serde(default)]
    pub misplaced: Option<f32>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Deserialize)]
pub enum Hours {
    #[default]
    Any,
    Day,
    Night,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Deserialize)]
pub enum Habitat {
    /// Standing on a block, out of any liquid.
    #[default]
    Ground,
    /// In a liquid that harms nobody.
    Water,
}

/// `creature_spawns/<name>.ron`: where, when and how a species appears. An empty list means
/// anywhere.
#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(rename = "CreatureSpawn", deny_unknown_fields)]
pub struct CreatureSpawnDef {
    pub creature: Identifier,
    pub category: Identifier,
    /// Its share among the rules of its category that fit a place.
    #[serde(default = "one")]
    pub weight: u32,
    #[serde(default)]
    pub dimensions: Vec<Identifier>,
    #[serde(default)]
    pub biomes: Vec<Identifier>,
    #[serde(default)]
    pub habitat: Habitat,
    /// The blocks it appears on; any full opaque block, if none is named.
    #[serde(default)]
    pub on: Vec<Identifier>,
    /// Least and most light, 0 to 15. New land is looked at as by day.
    #[serde(default = "any_light")]
    pub light: (u8, u8),
    /// Lowest and highest feet, in blocks from the bottom of the world.
    #[serde(default = "any_height")]
    pub heights: (i32, i32),
    /// In natural caves only: neither under the sky nor in what someone built.
    #[serde(default)]
    pub caves: bool,
    /// New land is settled at any hour.
    #[serde(default)]
    pub hours: Hours,
    /// How many appear together, at least and at most.
    #[serde(default = "alone")]
    pub group: (u16, u16),
    /// Farthest from the first one, in blocks.
    #[serde(default)]
    pub spread: u16,
    /// Share of young ones, never the first of a group.
    #[serde(default)]
    pub young: f32,
    /// What some have on their head, and the share of them that do.
    #[serde(default)]
    pub helmets: Vec<(Identifier, f32)>,
    /// Nearest and farthest from the player, in blocks. New land only minds the nearest.
    pub distance: (f64, f64),
}

fn one() -> u32 {
    1
}

fn any_light() -> (u8, u8) {
    (0, 15)
}

fn any_height() -> (i32, i32) {
    (0, crate::coords::WORLD_HEIGHT - 1)
}

fn alone() -> (u16, u16) {
    (1, 1)
}

/// What some of a species have on their head, and the share of each.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Helmets(pub Vec<(ItemId, f32)>);

impl Helmets {
    /// What one of them has; `luck` from 0 to 1.
    pub fn draw(&self, mut luck: f32) -> Option<ItemId> {
        let drawn = self.0.iter().find(|(_, share)| {
            luck -= share;
            luck < 0.0
        });
        drawn.map(|&(helmet, _)| helmet)
    }
}

/// A rule whose names are found.
#[derive(Debug, Clone, PartialEq)]
pub struct SpawnRule {
    pub kind: EntityTypeId,
    /// Index in `Spawning::categories`.
    pub category: usize,
    pub on: Vec<BlockId>,
    pub helmets: Helmets,
    pub def: CreatureSpawnDef,
}

impl SpawnRule {
    /// Whether it may be drawn in this dimension and this biome, neither always known.
    pub fn lives_in(&self, dimension: Option<&Identifier>, biome: Option<&Identifier>) -> bool {
        let among = |all: &[Identifier], one: Option<&Identifier>| {
            all.is_empty() || one.is_some_and(|one| all.contains(one))
        };
        among(&self.def.dimensions, dimension) && among(&self.def.biomes, biome)
    }

    pub fn is_its_hour(&self, day: bool) -> bool {
        match self.def.hours {
            Hours::Any => true,
            Hours::Day => day,
            Hours::Night => !day,
        }
    }

    pub fn likes_light(&self, light: f64) -> bool {
        let (least, most) = self.def.light;
        (f64::from(least)..=f64::from(most)).contains(&light)
    }

    pub fn likes_height(&self, y: i32) -> bool {
        (self.def.heights.0..=self.def.heights.1).contains(&y)
    }
}

/// Every rule and category of the packs.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Spawning {
    pub categories: Vec<(Identifier, SpawnCategory)>,
    pub rules: Vec<SpawnRule>,
    pub refuge: Refuge,
    species: BTreeMap<EntityTypeId, usize>,
}

impl Spawning {
    /// Takes the other categories away, with their rules, to simulate part of the game.
    pub fn retain_categories(&mut self, keep: impl Fn(&Identifier) -> bool) {
        let mut places = BTreeMap::new();
        for (index, (id, _)) in self.categories.iter().enumerate() {
            if keep(id) {
                places.insert(index, places.len());
            }
        }
        self.categories.retain(|(id, _)| keep(id));
        self.rules
            .retain(|rule| places.contains_key(&rule.category));
        self.species
            .retain(|_, category| places.contains_key(category));
        let rules = self.rules.iter_mut().map(|rule| &mut rule.category);
        for category in rules.chain(self.species.values_mut()) {
            *category = places[category];
        }
    }

    /// The category a species is counted in, if some rule makes it appear.
    pub fn category_of(&self, kind: EntityTypeId) -> Option<usize> {
        self.species.get(&kind).copied()
    }

    pub fn category(&self, index: usize) -> Option<&SpawnCategory> {
        self.categories.get(index).map(|(_, category)| category)
    }

    /// The most creatures of a category, when there may be `most` in all: every category
    /// gives way alike, and keeps its share whatever the others do. The shares make up
    /// `most`, no more.
    pub fn limit(&self, index: usize, most: u32) -> u32 {
        let limits = || (self.categories.iter()).map(|(_, category)| u64::from(category.limit));
        let (all, most) = (limits().sum::<u64>(), u64::from(most));
        let Some(own) = limits().nth(index) else {
            return 0;
        };
        if all <= most {
            return own as u32;
        }
        let share = |limit: u64| limit * most / all;
        let rest = |limit: u64| limit * most % all;
        // What the divisions leave goes to those that lost the most by them.
        let over = most - limits().map(share).sum::<u64>();
        let before = (limits().enumerate())
            .filter(|&(other, limit)| {
                rest(limit) > rest(own) || rest(limit) == rest(own) && other < index
            })
            .count() as u64;
        (share(own) + u64::from(before < over)) as u32
    }
}
