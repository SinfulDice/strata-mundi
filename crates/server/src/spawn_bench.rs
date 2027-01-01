//! Creatures appearing on the terrain of the game, for the `spawns` benchmark: the modules
//! it needs are private.

mod duel;
mod farm;
mod lodging;
mod night;
mod player;
mod series;
mod team;

pub use duel::Duel;
pub use farm::Harvest;
pub use lodging::Lodging;
pub use night::{Outcome, Scene};
pub use player::{Armour, Arms};
pub use series::{likely, mean_error, median, series};
pub use team::{Cost, Gear, Part};

use crate::ecs::{Entity, Mob};
use crate::game::Game;
use crate::generation::GenerationWorkers;
use crate::loader::{ColumnLoader, Viewer};
use crate::rules::BlockRules;
use crate::save::{BlockNames, RegionStore};
use glam::DVec3;
use std::collections::BTreeMap;
use std::sync::Arc;
use std::time::Duration;
use strata_core::content::Content;
use strata_core::dimension::DimensionId;
use strata_core::pack::PackSet;
use strata_core::physics::Body;
use strata_protocol::GameMode;
use strata_worldgen::{Generator, Seed, WorldgenContent};

/// A player standing where the world begins, everything loaded around them.
pub struct Wilds {
    game: Game,
    loader: ColumnLoader,
    seed: u64,
}

/// Monsters around, and those under the open sky: the others are in caves or shelters.
#[derive(Debug, Clone, Copy)]
pub struct Census {
    pub monsters: usize,
    pub outside: usize,
    pub animals: usize,
}

/// What the worlds are made from, read once: a pack changed meanwhile changes none of them.
pub struct Ground(Arc<WorldgenContent>, DimensionId);

impl Ground {
    /// `None` without the packs of the game.
    pub fn read(packs: &PackSet, content: &Content) -> Option<Self> {
        let terra: strata_core::id::Identifier = "strata:terra".parse().ok()?;
        let worldgen = WorldgenContent::load(packs, &content.blocks, &terra, &mut Vec::new())?;
        Some(Self(Arc::new(worldgen), DimensionId(terra)))
    }
}

impl Wilds {
    /// `None` without the packs of the game.
    pub fn new(packs: &PackSet, seed: u64, view_distance: u32) -> Option<Self> {
        let content = Content::load(packs, &PackSet::default()).0;
        let ground = Ground::read(packs, &content)?;
        Self::of(&ground, &content, seed, view_distance)
    }

    /// With the content of the packs, changed to compare settings. `None` if the system
    /// gives no thread.
    pub fn of(ground: &Ground, content: &Content, seed: u64, view_distance: u32) -> Option<Self> {
        let Ground(worldgen, terra) = ground;
        let generator = Arc::new(Generator::new(Seed(seed), Arc::clone(worldgen)));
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
        game.set_world_seed(seed, terra);
        game.set_biomes(biomes);
        game.set_spawn(feet);
        game.set_view_distance(view_distance);
        let viewer = Viewer {
            x: feet.x,
            z: feet.z,
            yaw: 0.0,
            view_distance,
        };
        // Ways are found within the tick, or the monsters of a busy machine would think
        // later than those of an idle one.
        game.find_ways_at_once();
        loop {
            loader.update(&viewer);
            if loader.is_complete(&viewer) {
                break;
            }
            std::thread::sleep(Duration::from_millis(1));
        }
        let mut wilds = Self { game, loader, seed };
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

    /// World option « wild_danger », in percent.
    pub fn set_danger(&mut self, percent: u16) {
        self.game.set_wild_danger(percent);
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
            .filter(|(_, mob)| self.is_monster(mob))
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

    fn is_monster(&self, mob: &Mob) -> bool {
        (self.game.rules.mob(mob.kind)).is_some_and(|def| def.hostile)
    }

    fn place(&self, entity: Entity) -> Option<DVec3> {
        self.game.ecs.bodies.get(entity).map(|body| body.position)
    }

    /// Takes every monster away.
    pub fn clear(&mut self) {
        let monsters = self.game.ecs.mobs.iter();
        let monsters: Vec<Entity> = monsters
            .filter(|(_, mob)| self.is_monster(mob))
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
            if !self.is_monster(mob) {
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
