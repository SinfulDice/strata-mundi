//! Creatures appearing on the terrain of the game, for the `spawns` benchmark: the modules
//! it needs are private.

use crate::ecs::Entity;
use crate::game::Game;
use crate::generation::GenerationWorkers;
use crate::loader::{ColumnLoader, Viewer};
use crate::rules::BlockRules;
use crate::save::{BlockNames, RegionStore};
use glam::DVec3;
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

/// Monsters around, and those near the height of the player: outside, not in caves.
#[derive(Debug, Clone, Copy)]
pub struct Census {
    pub monsters: usize,
    pub outside: usize,
    pub animals: usize,
}

impl Wilds {
    /// `None` without the packs of the game.
    pub fn new(packs: &PackSet, seed: u64, view_distance: u32) -> Option<Self> {
        let content = Content::load(packs, &PackSet::default()).0;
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
        let rules = BlockRules::new(&content);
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

    pub fn census(&self) -> Census {
        let mut census = Census {
            monsters: 0,
            outside: 0,
            animals: 0,
        };
        let level = self.game.player_body().map_or(0.0, |body| body.position.y);
        for (entity, mob) in self.game.ecs.mobs.iter() {
            if mob.kind != self.monster {
                census.animals += 1;
                continue;
            }
            census.monsters += 1;
            let body = self.game.ecs.bodies.get(entity);
            census.outside += usize::from(body.is_some_and(|body| body.position.y > level - 12.0));
        }
        census
    }
}
