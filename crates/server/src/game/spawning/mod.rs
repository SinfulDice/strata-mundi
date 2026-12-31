//! Creatures appearing by themselves, by the rules of the packs (`strata_core::spawning`):
//! groups settled once on new land (`settle`), others now and then around the player
//! (`Game::wave`), and those left behind vanishing (`vanish`). What makes a place right for a
//! rule is in `place`, the same for all.
//!
//! Everything is drawn from the seed of the world, the tick or the column: the same world
//! goes the same way. The places and the lights looked at in a tick are counted (`Budget`).

mod homes;
mod place;
mod roof;
mod settle;
mod vanish;

use super::Game;
use crate::clock::TICKS_PER_SECOND;
use crate::ecs::{Entity, Mob};
use crate::loader::ColumnLoader;
use glam::{DVec3, IVec3};
pub(super) use place::is_free;
use place::{No, Want};
use roof::Plan;
use std::collections::{HashMap, VecDeque};
use strata_core::content::EntityTypeId;
use strata_core::coords::{BlockPos, ColumnPos, SECTION_SIZE};
use strata_core::rng::Rng;
use strata_core::spawning::{Helmets, SpawnCategory, SpawnRule};
use strata_protocol::{GameMode, MAX_CREATURE_LIMIT};

/// Spots looked at in a tick, each going down through some blocks, and lights.
const SPOTS_PER_TICK: u32 = 32;
const LIGHTS_PER_TICK: u32 = 8;
/// Spots tried for the first of a group, then for each of the others.
const TRIES: u32 = 4;
/// Blocks above the player from which the ground is looked for, and how far down.
const ABOVE: f32 = 24.0;
const DOWN: i32 = 32;
/// The others of a group are looked for so much above and below the first.
const LEVELS: i32 = 4;

/// Creatures of a category at most, those someone cares about included: so many times its
/// share of the setting, and never fewer than a small farm.
const FARMED: u32 = 2;
const SMALL_FARM: u32 = 16;

/// What is left to look at in this tick, for the waves; new land has its own.
struct Budget {
    spots: u32,
    lights: u32,
}

impl Default for Budget {
    fn default() -> Self {
        Self {
            spots: SPOTS_PER_TICK,
            lights: LIGHTS_PER_TICK,
        }
    }
}

fn take(left: &mut u32) -> bool {
    let some = *left > 0;
    *left = left.saturating_sub(1);
    some
}

/// What the game keeps to make creatures appear.
#[derive(Debug)]
pub struct Population {
    /// World option: creatures appear.
    allowed: bool,
    /// Setting: the most of them, all categories together.
    most: u32,
    /// World option: how much more dangerous it is far from lights and buildings (1: as the
    /// packs say).
    danger: f32,
    homes: homes::Homes,
    /// The tick of the next wave of each category.
    next: HashMap<usize, u64>,
    roof: roof::Roof,
    /// New land that may get its group, looked at in turn, and the tick each came.
    unsettled: VecDeque<ColumnPos>,
    came: HashMap<ColumnPos, u64>,
    /// Off to test the rest of the game alone.
    #[cfg(any(test, feature = "bench"))]
    pub(crate) still: bool,
}

impl Default for Population {
    fn default() -> Self {
        Self {
            allowed: true,
            most: MAX_CREATURE_LIMIT,
            danger: 1.0,
            homes: homes::Homes::default(),
            next: HashMap::new(),
            roof: roof::Roof::default(),
            unsettled: VecDeque::new(),
            came: HashMap::new(),
            #[cfg(any(test, feature = "bench"))]
            still: false,
        }
    }
}

#[cfg(test)]
impl Population {
    /// Columns still to be looked at.
    pub(crate) fn waiting(&self) -> Vec<ColumnPos> {
        self.unsettled.iter().copied().collect()
    }

    /// The tick of the next wave of each category.
    pub(crate) fn coming(&self) -> Vec<u64> {
        self.next.values().copied().collect()
    }
}

/// A group about to appear: its species, and where each stands.
struct Group {
    kind: EntityTypeId,
    /// Share of young ones.
    young: f32,
    helmets: Helmets,
    places: Vec<DVec3>,
}

impl Group {
    fn new(rule: &SpawnRule, places: Vec<DVec3>) -> Self {
        Self {
            kind: rule.kind,
            young: rule.def.young,
            helmets: rule.helmets.clone(),
            places,
        }
    }
}

impl Game {
    /// World option: creatures appear by themselves.
    pub fn set_creature_spawning(&mut self, allowed: bool) {
        self.population.allowed = allowed;
    }

    /// The most creatures that appear by themselves (setting).
    pub fn set_creature_limit(&mut self, most: u32) {
        self.population.most = most.min(MAX_CREATURE_LIMIT);
    }

    pub(crate) fn spawning_tick(&mut self, loader: &mut ColumnLoader) {
        #[cfg(any(test, feature = "bench"))]
        if self.population.still {
            return;
        }
        self.homes_tick(loader);
        self.roof_tick(loader);
        self.vanish_tick(loader);
        self.settle_tick(loader);
        if !self.population.allowed {
            return;
        }
        let mut budget = Budget::default();
        let spawning = std::sync::Arc::clone(&self.rules.spawning);
        for (index, (_, category)) in spawning.categories.iter().enumerate() {
            // More often in a world where the wild is more dangerous than the packs say.
            let every = category.every / self.wildest_share(index).max(1.0);
            let period = (every * TICKS_PER_SECOND as f32).round() as u64;
            // Each category has its own tick.
            let first = index as u64 * 7;
            let next = self.population.next.get(&index).copied().unwrap_or(first);
            if period == 0 || self.tick < next {
                continue;
            }
            let again = match self.call(index, category, loader, &mut budget) {
                // The rare dark places of a day, among them those built for it, are found
                // in the end.
                Err(No::Never | No::NotNow | No::Spent) if category.monsters => {
                    period.min(TICKS_PER_SECOND.into())
                }
                // Lights and buildings kept them away: that was their turn.
                Ok(()) | Err(_) => period,
            };
            self.population.next.insert(index, self.tick + again);
        }
    }

    /// The turn of a category: a group comes, if there is room for it and a place.
    fn call(
        &mut self,
        index: usize,
        category: &SpawnCategory,
        loader: &ColumnLoader,
        budget: &mut Budget,
    ) -> Result<(), No> {
        if !self.may_appear(index) {
            return Ok(());
        }
        let ceiling = category.refill.unwrap_or(u32::MAX);
        let room = self
            .room_for(index)
            .min(ceiling.saturating_sub(self.count_of(index)));
        let Some(plan) = self.plan(index, room, loader) else {
            return Ok(());
        };
        let found = self.wave(index, &plan, loader, budget);
        let side = |group: &Group| group.places.first().map(|&at| self.is_roofed(at, loader));
        match &found {
            Ok(group) => {
                let side = side(group);
                self.note_search(index, &plan, side);
            }
            Err(No::Never) => self.note_search(index, &plan, None),
            Err(_) => {}
        }
        let group = found?;
        if plan.swap && !self.give_way(index, group.places.len(), loader) {
            return Ok(());
        }
        self.appear(&group, index as u64);
        Ok(())
    }

    /// Whether creatures of a category may appear now, wherever that is.
    fn may_appear(&self, category: usize) -> bool {
        let monsters = (self.rules.spawning.category(category)).is_none_or(|c| c.monsters);
        let Some(control) = self.ecs.controls.get(self.player) else {
            return false;
        };
        let settled = !self.arriving && self.tick >= self.settled_from && !self.is_dead();
        let up = control.sleeping.is_none() && control.mode != GameMode::Spectator;
        settled && up && (self.monsters || !monsters)
    }

    /// How many of a category there are; those someone cares about are not counted.
    pub(crate) fn count_of(&self, category: usize) -> u32 {
        let counted = |mob: &Mob| {
            self.rules.spawning.category_of(mob.kind) == Some(category) && !mob.is_kept()
        };
        (self.ecs.mobs.iter())
            .filter(|(_, mob)| counted(mob))
            .count() as u32
    }

    /// Its own share, less of it where the player is among lights and buildings: too many of
    /// the others take nothing from it.
    fn room_for(&self, category: usize) -> u32 {
        self.share_here(category)
            .saturating_sub(self.count_of(category))
            .min(self.farm_room(Some(category)))
    }

    /// How many more of a category there may be, raised ones included: taking care of those
    /// that come does not bring others for ever.
    pub(in crate::game) fn farm_room(&self, category: Option<usize>) -> u32 {
        let spawning = &self.rules.spawning;
        let share = category.map_or(0, |index| spawning.limit(index, self.population.most));
        let all = (self.ecs.mobs.iter())
            .filter(|(_, mob)| spawning.category_of(mob.kind) == category)
            .count() as u32;
        (share * FARMED).max(SMALL_FARM).saturating_sub(all)
    }

    /// How many of a category there may be where the player is.
    fn share_here(&self, category: usize) -> u32 {
        let spawning = &self.rules.spawning;
        let share = spawning.limit(category, self.population.most);
        let here = self.player_body().map_or(DVec3::ZERO, |body| body.position);
        let wild = self.wild_share(category, here).min(1.0);
        (f64::from(share) * f64::from(wild)).round() as u32
    }

    /// Looks for a place around the player: the draw of the tick, whatever came before.
    fn wave(
        &self,
        category: usize,
        plan: &Plan,
        loader: &ColumnLoader,
        budget: &mut Budget,
    ) -> Result<Group, No> {
        let player = self.player_body().ok_or(No::Never)?.position;
        let mut rng = self.lot(self.tick, category as u64);
        let day = self.is_day();
        let spawning = &self.rules.spawning;
        let rules: Vec<&SpawnRule> = (spawning.rules.iter())
            .filter(|rule| rule.category == category && rule.is_its_hour(day))
            .collect();
        let far = (rules.iter().map(|rule| rule.def.distance.1)).fold(0.0, f64::max);
        // In the rooms someone built first, then anywhere.
        let wild = spawning.category(category).and_then(|c| c.wild);
        let share = wild.map_or(0.0, |wild| wild.built * self.population.danger.min(1.0));
        let built = match rng.unit() < share && plan.side != Some(false) {
            true => self.population.homes.built(player, far),
            false => Vec::new(),
        };
        let rooms = if built.is_empty() { 0 } else { TRIES };
        let wildest = self.wildest_share(category).max(1.0);
        // One draw for all the rooms: trying again must not wear down what a refuge gives.
        // Elsewhere, the first refuge met ends the wave.
        let room_luck = self.lot(self.tick, category as u64 ^ 0x5AFE).unit() * wildest;
        let mut kept_away = false;
        for turn in 0..rooms + TRIES {
            let in_room = turn < rooms;
            let angle = f64::from(rng.unit()) * std::f64::consts::TAU;
            let away = f64::from(rng.unit()).sqrt() * far;
            let at = player + DVec3::new(angle.cos(), 0.0, angle.sin()) * away;
            let from = player.y + f64::from(rng.signed() * ABOVE);
            let cell = at.with_y(from).floor().as_ivec3();
            let cell = match in_room {
                true => within(&built, &mut rng).unwrap_or(cell),
                false => cell,
            };
            let cell = BlockPos::new(cell.x, cell.y, cell.z);
            let fits =
                |rule: &&SpawnRule| !(rule.def.caves && (in_room || plan.side == Some(false)));
            let there = rules.iter().copied().filter(fits);
            let Some(rule) = self.draw_rule(there, cell, loader, &mut rng) else {
                continue;
            };
            let want = Want {
                rule,
                near: rule.def.distance.0,
                far: rule.def.distance.1,
                daylight: self.daylight,
                unseen: true,
                waits: false,
                covered: plan.side,
                in_room,
                across: plan.across,
                luck: match in_room {
                    true => room_luck,
                    false => rng.unit() * wildest,
                },
            };
            let down = if in_room { SECTION_SIZE } else { DOWN };
            match self.group_at(&want, (cell, down), plan.room, (loader, &mut rng, budget)) {
                Ok(places) => return Ok(Group::new(rule, places)),
                Err(No::Refuge) if in_room => kept_away = true,
                Err(no @ (No::Spent | No::Refuge)) => return Err(no),
                Err(No::Never | No::NotNow) => {}
            }
        }
        Err(if kept_away { No::Refuge } else { No::Never })
    }

    /// One of the rules that hold in the dimension and the biome of a place, by weight.
    fn draw_rule<'a>(
        &self,
        rules: impl Iterator<Item = &'a SpawnRule>,
        at: BlockPos,
        loader: &ColumnLoader,
        rng: &mut Rng,
    ) -> Option<&'a SpawnRule> {
        let biome = loader.biome(at)?;
        let biome = self.biomes.get(usize::from(biome.0));
        let there: Vec<&SpawnRule> = rules
            .filter(|rule| rule.lives_in(self.dimension.as_ref(), biome))
            .collect();
        let all: u64 = there.iter().map(|rule| u64::from(rule.def.weight)).sum();
        let mut drawn = rng.next_u64().checked_rem(all)?;
        there.into_iter().find(|rule| {
            let weight = u64::from(rule.def.weight);
            let found = drawn < weight;
            drawn = drawn.saturating_sub(weight);
            found
        })
    }

    fn appear(&mut self, group: &Group, salt: u64) -> Vec<Entity> {
        let mut rng = self.lot(self.tick, salt ^ 0xFACE);
        (group.places.iter().enumerate())
            .filter_map(|(index, &at)| {
                let yaw = rng.unit() * std::f32::consts::TAU;
                let young = rng.unit() < group.young && index > 0;
                let helmet = group.helmets.draw(rng.unit());
                let mob = self.spawn_mob(group.kind, at, yaw)?;
                if let Some(helmet) = helmet {
                    self.put_helmet_on(mob, helmet);
                }
                if young {
                    self.make_young(mob);
                }
                Some(mob)
            })
            .collect()
    }

    /// Chance, the same for the same world.
    pub(in crate::game) fn lot(&self, what: u64, salt: u64) -> Rng {
        let mut rng = Rng::new(self.loot_seed ^ what.wrapping_mul(0x9E37_79B9_7F4A_7C15));
        Rng::new(rng.next_u64() ^ salt.wrapping_mul(0xD6E8_FEB8_6659_FD93))
    }
}

/// Somewhere at the top of one of these sections.
fn within(sections: &[IVec3], rng: &mut Rng) -> Option<IVec3> {
    let last = u16::try_from(sections.len().checked_sub(1)?).unwrap_or(u16::MAX);
    let low = sections.get(usize::from(rng.count((0, last))))?;
    let mut inside = || i32::from(rng.count((0, SECTION_SIZE as u16 - 1)));
    Some(*low + IVec3::new(inside(), SECTION_SIZE - 1, inside()))
}
