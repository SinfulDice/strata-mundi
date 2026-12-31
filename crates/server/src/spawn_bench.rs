//! Creatures appearing on the terrain of the game, for the `spawns` benchmark: the modules
//! it needs are private.

mod farm;
mod night;
mod team;

pub use farm::Harvest;
pub use night::{Gear, Lodging, Outcome, Scene};
pub use team::Cost;

use crate::ecs::Entity;
use crate::game::Game;
use crate::generation::GenerationWorkers;
use crate::loader::{ColumnLoader, Viewer};
use crate::rules::BlockRules;
use crate::save::{BlockNames, RegionStore};
use glam::DVec3;
use std::collections::BTreeMap;
use std::sync::Arc;
use std::time::Duration;
use strata_core::content::{Content, EntityTypeId};
use strata_core::dimension::DimensionId;
use strata_core::pack::PackSet;
use strata_core::physics::Body;
use strata_protocol::GameMode;
use strata_worldgen::{Generator, Seed, WorldgenContent};

/// A player standing where the world begins, everything loaded around them.
pub struct Wilds {
    game: Game,
    loader: ColumnLoader,
    monster: EntityTypeId,
}

/// Monsters around, and those under the open sky: the others are in caves or shelters.
#[derive(Debug, Clone, Copy)]
pub struct Census {
    pub monsters: usize,
    pub outside: usize,
    pub animals: usize,
}

impl Wilds {
    /// `None` without the packs of the game.
    pub fn new(packs: &PackSet, seed: u64, view_distance: u32) -> Option<Self> {
        Self::of(
            packs,
            &Content::load(packs, &PackSet::default()).0,
            seed,
            view_distance,
        )
    }

    /// With the content of the packs, changed to compare settings.
    pub fn of(packs: &PackSet, content: &Content, seed: u64, view_distance: u32) -> Option<Self> {
        let terra: strata_core::id::Identifier = "strata:terra".parse().ok()?;
        let worldgen = WorldgenContent::load(packs, &content.blocks, &terra, &mut Vec::new())?;
        let generator = Arc::new(Generator::new(Seed(seed), Arc::new(worldgen)));
        let biomes = generator.content().biomes().iter();
        let biomes = biomes.map(|biome| biome.id.clone()).collect();
        let spawn = generator.spawn_point();
        let feet = DVec3::new(
            f64::from(spawn.x) + 0.5,
            f64::from(spawn.y),
            f64::from(spawn.z) + 0.5,
        );
        let store = RegionStore::in_memory(Arc::new(BlockNames::new(&content.blocks)));
        let workers = GenerationWorkers::spawn(2, generator).ok()?;
        let mut loader = ColumnLoader::new(workers, store);
        let rules = BlockRules::new(content);
        let mut game = Game::new(rules, 5_000, Body::at(feet), GameMode::Survival);
        game.set_world_seed(seed, &DimensionId(terra));
        game.set_biomes(biomes);
        game.set_spawn(feet);
        game.set_view_distance(view_distance);
        let viewer = Viewer {
            x: feet.x,
            z: feet.z,
            yaw: 0.0,
            view_distance,
        };
        let mut quiet = 0;
        while quiet < 100 {
            quiet = if loader.update(&viewer).is_empty() {
                quiet + 1
            } else {
                0
            };
            std::thread::sleep(Duration::from_millis(5));
        }
        let monster = content.entities.key(&"strata:zombie".parse().ok()?)?;
        let mut wilds = Self {
            game,
            loader,
            monster,
        };
        // The land settles, the player has arrived.
        (0..200).for_each(|_| wilds.live());
        Some(wilds)
    }

    pub fn set_night(&mut self, night: bool) {
        self.game.set_daylight(if night { 0.0 } else { 1.0 });
    }

    pub fn set_limit(&mut self, most: u32) {
        self.game.set_creature_limit(most);
    }

    /// One tick of the whole game, the player unhurt.
    pub fn live(&mut self) {
        if let Some(health) = self.game.ecs.healths.get_mut(self.game.player) {
            health.current = health.max;
        }
        self.game.tick(&mut self.loader);
        self.game.take_messages();
    }

    /// One tick of what makes creatures appear and vanish, `later` ticks after the last.
    pub fn appear(&mut self, later: u64) {
        self.game.tick += later;
        self.game.spawning_tick(&mut self.loader);
    }

    /// Seconds each monster there from the first to the last of `ticks` stood still at the
    /// longest, sorted; those who hold the player are left out.
    pub fn stillness(&mut self, ticks: u32) -> Vec<f32> {
        const MOVED: f64 = 0.5;
        const HELD: f64 = 4.0;
        let start = self.game.ecs.mobs.iter();
        let mut watched: Vec<(Entity, DVec3, u32, u32)> = start
            .filter(|(_, mob)| mob.kind == self.monster)
            .filter_map(|(entity, _)| Some((entity, self.place(entity)?, 0, 0)))
            .collect();
        for _ in 0..ticks {
            self.live();
            let player = self.place(self.game.player).unwrap_or_default();
            watched.retain(|&(entity, ..)| {
                (self.place(entity)).is_some_and(|at| at.distance(player) > HELD)
            });
            for (entity, from, now, longest) in &mut watched {
                let at = self.place(*entity).unwrap_or(*from);
                *now += 1;
                if at.distance(*from) > MOVED {
                    (*from, *now) = (at, 0);
                }
                *longest = (*longest).max(*now);
            }
        }
        let longest = watched.iter().map(|&(.., longest)| longest as f32 / 20.0);
        let mut longest: Vec<f32> = longest.collect();
        longest.sort_by(f32::total_cmp);
        longest
    }

    fn place(&self, entity: Entity) -> Option<DVec3> {
        self.game.ecs.bodies.get(entity).map(|body| body.position)
    }

    /// Takes every monster away.
    pub fn clear(&mut self) {
        let monsters = self.game.ecs.mobs.iter();
        let monsters: Vec<Entity> = monsters
            .filter(|(_, mob)| mob.kind == self.monster)
            .map(|(entity, _)| entity)
            .collect();
        for entity in monsters {
            self.game.remove_mob(entity);
        }
    }

    /// How many of each species there are.
    pub fn kinds(&self, content: &Content) -> BTreeMap<String, usize> {
        let mut kinds = BTreeMap::new();
        for (_, mob) in self.game.ecs.mobs.iter() {
            if let Some(id) = content.entities.identifier(mob.kind) {
                *kinds.entry(id.to_string()).or_default() += 1;
            }
        }
        kinds
    }

    pub fn census(&self) -> Census {
        let mut census = Census {
            monsters: 0,
            outside: 0,
            animals: 0,
        };
        for (entity, mob) in self.game.ecs.mobs.iter() {
            if mob.kind != self.monster {
                census.animals += 1;
                continue;
            }
            census.monsters += 1;
            let open = |at| !self.game.is_roofed(at, &self.loader);
            census.outside += usize::from(self.place(entity).is_some_and(open));
        }
        census
    }
}
