//! The surface and the caves share the creatures of a category (`SpawnCategory::apart`): by
//! night, those of the caves under the player must not leave the surface empty.

use super::Game;
use crate::clock::TICKS_PER_SECOND;
use crate::ecs::Entity;
use crate::loader::ColumnLoader;
use glam::DVec3;
use std::collections::HashMap;
use strata_core::content::BlockId;
use strata_core::coords::BlockPos;
use strata_core::light::MAX_LIGHT;

/// Seconds on the other side of a roof before it becomes the player's.
const SETTLED: u64 = 30;
/// Searches in vain, one a second, after which the player's side is said to have no place
/// for them: by day outside, the caves and the dark rooms may have them all.
const BARREN: u32 = 5;
/// Blocks of ground above a cave, at least.
const DEPTH: usize = 5;

#[derive(Debug, Default)]
pub(super) struct Roof {
    /// Whether the player is under one, and the last tick they were seen on that side.
    side: Option<bool>,
    since: u64,
    /// Searches in vain on the player's side, by category.
    vain: HashMap<usize, u32>,
}

impl Roof {
    pub fn side(&self) -> Option<bool> {
        self.side
    }
}

/// Where a group may come.
#[derive(Debug, Clone, Copy)]
pub(super) struct Plan {
    pub room: u32,
    /// Under a roof or not; either if `None`.
    pub side: Option<bool>,
    /// How many of the group may be across a roof from the player.
    pub across: u32,
    /// As many must give their place.
    pub swap: bool,
}

impl Game {
    /// Whether something opaque is above, however high: a cave, a building, not a tree.
    pub(crate) fn is_roofed(&self, at: DVec3, loader: &ColumnLoader) -> bool {
        let feet = at.floor().as_ivec3();
        let cell = BlockPos::new(feet.x, feet.y, feet.z);
        self.roof_over(cell, loader).is_some()
    }

    /// Deep under ground nobody laid: a roof of logs on bare earth is no cave. What the day
    /// reaches, as under an arch, is told apart by its light (`suits`).
    pub(in crate::game) fn is_in_a_cave(&self, cell: BlockPos, loader: &ColumnLoader) -> bool {
        let below = BlockPos {
            y: cell.y - 1,
            ..cell
        };
        let is_wild = |block: BlockId| !self.is_built(block);
        loader.block(below).is_some_and(is_wild)
            && self.roof_over(cell, loader).is_some_and(is_wild)
            && self
                .opaque_over(cell, loader)
                .filter(|&b| is_wild(b))
                .take(DEPTH)
                .count()
                == DEPTH
    }

    /// Walls, furniture, chests, stations (`refuge.ron`).
    pub(in crate::game) fn is_built(&self, block: BlockId) -> bool {
        self.rules.spawning.refuge.sign(block).built
    }

    /// Whether what is underfoot and the first roof above are walls to the packs.
    pub(super) fn is_in_a_room(&self, cell: BlockPos, loader: &ColumnLoader) -> bool {
        let is_built = |block| self.is_built(block);
        let floor = loader.block(BlockPos {
            y: cell.y - 1,
            ..cell
        });
        floor.is_some_and(is_built) && self.roof_over(cell, loader).is_some_and(is_built)
    }

    fn roof_over(&self, cell: BlockPos, loader: &ColumnLoader) -> Option<BlockId> {
        self.opaque_over(cell, loader).next()
    }

    fn opaque_over(&self, cell: BlockPos, loader: &ColumnLoader) -> impl Iterator<Item = BlockId> {
        let top = (loader.column(cell.column())).map_or(0, strata_core::chunk::Column::top);
        (cell.y + 1..top)
            .filter_map(move |y| loader.block(BlockPos { y, ..cell }))
            .filter(|&block| self.rules.lights.opacity(block) == MAX_LIGHT)
    }

    /// The side of the player: the one they have been on for a while, not that of a tunnel
    /// they walk through.
    pub(super) fn roof_tick(&mut self, loader: &ColumnLoader) {
        let second = u64::from(TICKS_PER_SECOND);
        if !self.tick.is_multiple_of(second) {
            return;
        }
        let Some(at) = self.player_body().map(|body| body.position) else {
            return;
        };
        let now = self.is_roofed(at, loader);
        let tick = self.tick;
        let roof = &mut self.population.roof;
        if roof.side.is_none_or(|side| side == now) || tick >= roof.since + SETTLED * second {
            (roof.side, roof.since) = (Some(now), tick);
        }
    }

    /// Where the next group of a category may come, `room` being what is left of it.
    pub(super) fn plan(&self, category: usize, room: u32, loader: &ColumnLoader) -> Option<Plan> {
        let anywhere = Plan {
            room,
            side: None,
            across: u32::MAX,
            swap: false,
        };
        let apart = (self.rules.spawning.category(category)).and_then(|category| category.apart);
        let (Some(apart), Some(side)) = (apart, self.population.roof.side) else {
            return (room > 0).then_some(anywhere);
        };
        let share = self.share_here(category);
        let most = (share as f32 * apart).ceil() as u32;
        let there = self.across(category, side, loader).count() as u32;
        let vain = self.population.roof.vain.get(&category).copied();
        let barren = vain.unwrap_or(0) >= BARREN;
        // Room for less than the smallest group is no room.
        let fewest = (self.rules.spawning.rules.iter())
            .filter(|rule| rule.category == category)
            .map(|rule| u32::from(rule.def.group.0))
            .min()
            .unwrap_or(1);
        if room >= fewest && barren {
            return Some(anywhere);
        }
        if room < fewest {
            // Only for those the player's side lacks: a smaller setting, or a home around,
            // sends nobody away.
            let count = self.count_of(category);
            let lacking = (share.saturating_sub(most)).saturating_sub(count.saturating_sub(there));
            let (room, side) = match there.saturating_sub(most).min(lacking) {
                _ if count > share => return None,
                // Everyone is there: across the roof only, out of sight, some still give way.
                // A dark room is not empty for ever because the caves are full.
                swapped if swapped < fewest => (there, Some(!side)),
                swapped if barren => (swapped, None),
                swapped => (swapped, Some(side)),
            };
            return (room >= fewest).then_some(Plan {
                room,
                side,
                swap: true,
                ..anywhere
            });
        }
        let across = most.saturating_sub(there);
        Some(Plan {
            side: (across < fewest).then_some(side),
            across,
            ..anywhere
        })
    }

    /// Counts the searches in vain on the player's side alone, until one finds a place there.
    pub(super) fn note_search(&mut self, category: usize, plan: &Plan, found: Option<bool>) {
        let roof = &mut self.population.roof;
        if found.is_some() && found == roof.side {
            roof.vain.remove(&category);
        } else if found.is_none() && plan.side.is_some() && plan.side == roof.side {
            *roof.vain.entry(category).or_default() += 1;
        }
    }

    /// Those of a category on the other side of a roof from the player's `side`.
    fn across(
        &self,
        category: usize,
        side: bool,
        loader: &ColumnLoader,
    ) -> impl Iterator<Item = (Entity, DVec3)> {
        (self.ecs.mobs.iter())
            .filter(move |(_, mob)| {
                self.rules.spawning.category_of(mob.kind) == Some(category) && !mob.is_kept()
            })
            .filter_map(|(entity, _)| Some((entity, self.ecs.bodies.get(entity)?.position)))
            .filter(move |&(_, at)| self.is_roofed(at, loader) != side)
    }

    /// As many as come give their place across the roof, whoever they are; never near the
    /// player nor before their eyes. Whether there were enough of them.
    pub(super) fn give_way(
        &mut self,
        category: usize,
        count: usize,
        loader: &ColumnLoader,
    ) -> bool {
        let (Some(player), Some(side)) = (self.player_body(), self.population.roof.side) else {
            return false;
        };
        let player = player.position;
        let near = (self.rules.spawning.rules.iter())
            .filter(|rule| rule.category == category)
            .map(|rule| rule.def.distance.0)
            .fold(0.0, f64::max);
        let mut lot = self.lot(self.tick, category as u64 ^ 0x60E5);
        let mut going: Vec<(u64, Entity)> = self
            .across(category, side, loader)
            .filter(|&(entity, at)| {
                let body = self.ecs.bodies.get(entity);
                at.distance(player) >= near
                    && body.is_some_and(|body| !self.is_watched(loader, body))
            })
            .map(|(entity, _)| (lot.next_u64(), entity))
            .collect();
        if going.len() < count {
            return false;
        }
        going.sort_unstable_by_key(|&(drawn, _)| drawn);
        for &(_, entity) in going.iter().take(count) {
            self.remove_mob(entity);
        }
        true
    }
}
