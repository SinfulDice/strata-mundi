//! A herd on uneven ground, for the `mobs` benchmark: the modules it needs are private.

use crate::ecs::{Aim, Entity, MoveIntent, Travel};
use crate::game::{Game, mob_movement};
use crate::generation::GenerationWorkers;
use crate::loader::{ColumnLoader, Viewer};
use crate::rules::BlockRules;
use crate::save::{BlockNames, RegionStore};
use glam::{DVec2, DVec3};
use std::sync::Arc;
use std::time::{Duration, Instant};
use strata_core::chunk::Column;
use strata_core::content::{BlockId, Content};
use strata_core::coords::{BlockPos, ColumnPos, SECTION_SIZE};
use strata_core::inventory::ItemStack;
use strata_core::pack::PackSet;
use strata_core::physics::Body;
use strata_core::survival::EffectGrant;
use strata_protocol::GameMode;
use strata_worldgen::{Generator, Seed, WorldgenContent};

/// Half-width of the ground, in columns.
const REACH: i32 = 3;
/// Ticks a creature takes to walk around its circle.
const ROUND: f64 = 60.0;

pub struct Herd {
    game: Game,
    loader: ColumnLoader,
    mobs: Vec<Entity>,
    tick: u32,
}

impl Herd {
    /// `count` cows and zombies walking in circles; `None` without the packs of the game.
    pub fn new(packs: &PackSet, count: usize) -> Option<Self> {
        Self::on(packs, count, 1, &["strata:cow", "strata:zombie"])
    }

    /// `count` cows, by themselves: herds.
    pub fn cows(packs: &PackSet, count: usize) -> Option<Self> {
        Self::on(packs, count, 1, &["strata:cow"])
    }

    /// `count` cows and sheep raised on grass, whose food is thrown among them (`feed`).
    pub fn farm(packs: &PackSet, count: usize) -> Option<Self> {
        let mut herd = Self::on(packs, count, 1, &["strata:cow", "strata:sheep"])?;
        let grass = "strata:grass_block".parse().ok()?;
        let grass = Content::load(packs, &PackSet::default())
            .0
            .blocks
            .key(&grass)?;
        let side = REACH * SECTION_SIZE;
        for (x, z) in (-side..side).flat_map(|x| (-side..side).map(move |z| (x, z))) {
            let at = |y| BlockPos::new(x, y, z);
            let top = (62..66)
                .rev()
                .find(|&y| herd.loader.block(at(y)) != Some(BlockId::AIR))?;
            herd.loader.set_block(at(top), grass);
        }
        Some(herd)
    }

    /// `count` animals of the land, wolves among them.
    pub fn wildlife(packs: &PackSet, count: usize) -> Option<Self> {
        let kinds = [
            "strata:cow",
            "strata:chicken",
            "strata:rabbit",
            "strata:sheep",
            "strata:pig",
            "strata:chicken",
            "strata:rabbit",
            "strata:sheep",
            "strata:wolf",
        ];
        Self::on(packs, count, 1, &kinds)
    }

    /// `count` monsters of one species by night, after a player above their heads.
    pub fn monsters(packs: &PackSet, count: usize, species: &str) -> Option<Self> {
        let mut herd = Self::on(packs, count, 1, &[species])?;
        herd.set_night(true);
        herd.awaken();
        let body = herd.game.ecs.bodies.get_mut(herd.game.player)?;
        body.position.y += 12.0;
        Some(herd)
    }

    /// The player is heard running.
    pub fn alert(&mut self) {
        let player = self.game.player;
        if let Some(body) = self.game.ecs.bodies.get(player).copied() {
            (self.game).make_noise(strata_core::mind::Noise::Run, body.position, player);
        }
    }

    /// Sixteen ferns fall here and there.
    pub fn feed(&mut self) {
        let rules = &self.game.rules;
        let fern = ("strata:fern".parse().ok()).and_then(|id| rules.items().key(&id));
        let Some(fern) = fern.map(|fern| ItemStack::new(fern, 1, rules)) else {
            return;
        };
        for index in 0..16 {
            let place = |cell: i32| f64::from(cell) * 20.0 - 30.0;
            let at = DVec3::new(place(index % 4), 67.0, place(index / 4));
            self.game.spawn_drop(fern.clone(), at, DVec3::ZERO);
        }
    }

    /// Night falls, or day breaks.
    pub fn set_night(&mut self, night: bool) {
        self.game.set_daylight(if night { 0.0 } else { 1.0 });
    }

    fn on(packs: &PackSet, count: usize, threads: usize, kinds: &[&str]) -> Option<Self> {
        let content = Content::load(packs, &PackSet::default()).0;
        let terra = "strata:terra".parse().ok()?;
        let worldgen = WorldgenContent::load(packs, &content.blocks, &terra, &mut Vec::new())?;
        let generator = Arc::new(Generator::new(Seed(1), Arc::new(worldgen)));
        let store = RegionStore::in_memory(Arc::new(BlockNames::new(&content.blocks)));
        let workers = GenerationWorkers::spawn(threads, generator).ok()?;
        let mut loader = ColumnLoader::new(workers, store);
        let stone = content.blocks.key(&"strata:stone".parse().ok()?)?;
        for (x, z) in (-REACH..=REACH).flat_map(|x| (-REACH..=REACH).map(move |z| (x, z))) {
            loader.insert(ground(ColumnPos { x, z }, stone));
        }
        let body = Body::at(DVec3::new(0.5, 66.0, 0.5));
        let mut game = Game::new(BlockRules::new(&content), 5_000, body, GameMode::Creative);
        game.set_view_distance(REACH as u32);
        game.thinking = false;
        game.population.still = true;
        let kinds = kinds.iter().map(|name| {
            let id = name.parse().ok()?;
            content.entities.key(&id)
        });
        let kinds: Vec<_> = kinds.collect::<Option<_>>()?;
        let row = (count as f64).sqrt().ceil() as usize;
        let mut mobs = Vec::new();
        for index in 0..count {
            let place = |cell: usize| (cell as f64 / row as f64 - 0.5) * 80.0;
            let at = DVec3::new(place(index % row), 66.0, place(index / row));
            mobs.push(game.spawn_mob(kinds[index % kinds.len()], at, 0.0)?);
        }
        Some(Self {
            game,
            loader,
            mobs,
            tick: 0,
        })
    }

    /// How long the columns around the player take to come, on two threads, while `count`
    /// creatures are after someone out of reach who keeps moving.
    pub fn siege(packs: &PackSet, count: usize) -> Option<Duration> {
        let mut herd = Self::on(packs, count, 2, &["strata:cow", "strata:zombie"])?;
        let player = herd.game.player;
        let viewer = Viewer {
            x: 0.0,
            z: 0.0,
            yaw: 0.0,
            view_distance: 14,
        };
        let aim = Aim::Entity {
            entity: player,
            within: 1.0,
        };
        let (start, mut quiet) = (Instant::now(), 0);
        let mut last = start.elapsed();
        while quiet < 4 {
            herd.tick += 1;
            herd.game.tick += 1;
            let turn = f64::from(herd.tick) / 10.0;
            herd.game.ecs.bodies.get_mut(player)?.position =
                DVec3::new(turn.cos() * 12.0, 90.0, turn.sin() * 12.0);
            for &mob in &herd.mobs {
                herd.game.mob_go(mob, aim, true);
            }
            herd.game.mobs_tick(&mut herd.loader);
            for _ in 0..10 {
                match herd.loader.update(&viewer).is_empty() {
                    true => {}
                    false => (last, quiet) = (start.elapsed(), 0),
                }
                std::thread::sleep(Duration::from_millis(5));
            }
            quiet += 1;
        }
        Some(last)
    }

    fn think(&mut self) {
        self.tick += 1;
        for (index, &mob) in self.mobs.iter().enumerate() {
            let angle = (f64::from(self.tick) / ROUND + index as f64) * std::f64::consts::TAU;
            let intent = MoveIntent {
                heading: DVec2::from_angle(angle),
                ..MoveIntent::default()
            };
            self.game.ecs.intents.insert(mob, intent);
        }
    }

    /// One tick of the creatures: physics, crowds, harm and messages (their number).
    pub fn tick(&mut self) -> usize {
        self.think();
        self.game.tick += 1;
        self.game.mobs_tick(&mut self.loader);
        self.game.take_messages().len()
    }

    /// Each bears five effects for an hour.
    pub fn afflict(&mut self) {
        let effects = ["poison", "healing", "slowness", "haste", "invisible"];
        for &mob in &self.mobs {
            for name in effects {
                let grant = EffectGrant {
                    effect: strata_core::survival::engine(name),
                    seconds: 3600.0,
                    strength: 1.0,
                };
                self.game.give_effect(mob, &grant);
            }
        }
    }

    /// One tick of creatures going across the ground by the ways they find, and setting off
    /// again once there.
    pub fn travel(&mut self) -> usize {
        self.tick += 1;
        for (index, &mob) in self.mobs.iter().enumerate() {
            let state = self.game.mob_travel(mob);
            if matches!(state, Travel::Searching | Travel::Going) {
                continue;
            }
            let place = |salt: u32| f64::from((index as u32 * 37 + self.tick * salt) % 80) - 40.0;
            let at = DVec3::new(place(7), 64.0, place(13));
            self.game.mob_stop(mob);
            self.game.mob_go(mob, Aim::Place { at, within: 1.0 }, false);
        }
        self.game.tick += 1;
        self.game.mobs_tick(&mut self.loader);
        self.game.take_messages().len()
    }

    /// One tick of creatures left alone.
    pub fn rest(&mut self) -> usize {
        self.game.tick += 1;
        self.game.mobs_tick(&mut self.loader);
        self.game.take_messages().len()
    }

    /// Leaves them to their minds, the player among them, whom they may attack.
    pub fn awaken(&mut self) {
        self.game.thinking = true;
        self.game.set_mode(GameMode::Survival);
    }

    /// One tick of creatures doing as they please.
    pub fn live(&mut self) -> usize {
        if let Some(health) = self.game.ecs.healths.get_mut(self.game.player) {
            health.current = health.max;
        }
        self.game.tick += 1;
        self.game.mobs_tick(&mut self.loader);
        self.game.take_messages().len()
    }

    /// How many know of the player.
    pub fn informed(&self) -> usize {
        let thoughts = self.game.ecs.thoughts.iter();
        thoughts.filter(|(_, mind)| !mind.known.is_empty()).count()
    }

    /// How many are on their way.
    pub fn going(&self) -> usize {
        let going = |&&mob: &&Entity| self.game.mob_travel(mob) == Travel::Going;
        self.mobs.iter().filter(going).count()
    }

    /// The same with the physics only.
    pub fn physics(&mut self) {
        self.think();
        let terrain =
            crate::game::WorldTerrain::new(&self.loader, &self.game.rules, self.game.border);
        let loaded = |space: &_| terrain.loaded_around(space);
        mob_movement(
            &mut self.game.ecs,
            &self.game.rules,
            &terrain,
            (loaded, |_: &_| false),
        );
    }

    pub fn len(&self) -> usize {
        self.game.ecs.mobs.len()
    }

    pub fn is_empty(&self) -> bool {
        self.len() == 0
    }
}

/// Stone, one cell in five a block higher.
fn ground(pos: ColumnPos, stone: BlockId) -> Column {
    let mut column = Column::empty(pos);
    for (x, z) in (0..16).flat_map(|x| (0..16).map(move |z| (x, z))) {
        let top = if (x * 7 + z * 3) % 5 == 0 { 65 } else { 64 };
        for y in 40..top {
            column.set(x, y, z, stone);
        }
    }
    column
}
