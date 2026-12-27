//! New land gets its creatures once and for all: a group in some columns, drawn from the
//! seed and the place. The save remembers the land looked at (`MobStore::settle`), so that
//! nobody comes twice. Land someone changed before that stays empty.

use super::place::{No, Want};
use super::{Budget, Game, Group, TRIES};
use crate::loader::ColumnLoader;
use std::sync::Arc;
use strata_core::coords::{BlockPos, ColumnPos, SECTION_SIZE};
use strata_core::rng::Rng;
use strata_core::spawning::SpawnRule;

/// Columns of the queue looked at in a tick: most hold nobody.
const PER_TICK: usize = 32;
/// Ticks during which a column has only just come, and between two looks at an older one.
const FRESH: u64 = 100;
const PATIENCE: u64 = 20;
/// The ground is looked for from the top of the column, through trees.
const DOWN: i32 = 48;

impl Game {
    /// Columns that just came: those nobody has settled yet wait for their turn.
    pub(in crate::game) fn note_new_land(&mut self, loader: &mut ColumnLoader, pos: ColumnPos) {
        if loader.is_changed(pos) {
            self.population.homes.look_at(pos);
        }
        let spawning = &self.rules.spawning;
        let any = (spawning.categories.iter()).any(|(_, category)| category.settles > 0.0);
        if any && !loader.is_changed(pos) && !loader.mobs.is_settled(pos) {
            let known = self.population.came.insert(pos, self.tick);
            if known.is_none() {
                self.population.unsettled.push_back(pos);
            }
        }
    }

    pub(super) fn settle_tick(&mut self, loader: &mut ColumnLoader) {
        // One column with a herd in a tick.
        let mut searched = false;
        for _ in 0..PER_TICK.min(self.population.unsettled.len()) {
            let Some(pos) = self.population.unsettled.pop_front() else {
                return;
            };
            // Gone, it is noted again when it comes back; changed since, it is someone's.
            if loader.column(pos).is_none() || loader.mobs.is_settled(pos) || loader.is_changed(pos)
            {
                self.population.came.remove(&pos);
                continue;
            }
            // What waits for room or for the player to look away is in no hurry.
            let since = self.population.came.get(&pos).copied().unwrap_or_default();
            let fresh = self.tick.saturating_sub(since) < FRESH;
            let turn = self.tick.wrapping_add(salt(pos));
            let now = self.population.allowed && (fresh || turn.is_multiple_of(PATIENCE));
            match now
                .then(|| self.settlers((pos, fresh), loader, &mut searched))
                .flatten()
            {
                Some(groups) => {
                    loader.mobs.settle(pos);
                    self.population.came.remove(&pos);
                    for group in groups {
                        self.appear(&group, salt(pos));
                    }
                }
                None => self.population.unsettled.push_back(pos),
            }
        }
    }

    /// Who lives in a new column; `None` to ask again later.
    fn settlers(
        &self,
        (pos, fresh): (ColumnPos, bool),
        loader: &ColumnLoader,
        searched: &mut bool,
    ) -> Option<Vec<Group>> {
        let mut rng = self.lot(salt(pos), 0x5E77);
        let spawning = Arc::clone(&self.rules.spawning);
        let mut groups = Vec::new();
        let taken = *searched;
        for (index, (_, category)) in spawning.categories.iter().enumerate() {
            // Drawn whatever the category: each has its own luck.
            let mut own = Rng::new(rng.next_u64());
            if own.unit() >= category.settles {
                continue;
            }
            let around = (-1..=1).flat_map(|x| (-1..=1).map(move |z| (x, z)));
            let ready = around.into_iter().all(|(x, z)| {
                let beside = ColumnPos {
                    x: pos.x + x,
                    z: pos.z + z,
                };
                loader.column(beside).is_some() || !corner(beside).is_valid(self.border)
            });
            let room = self.room_for(index);
            let largest = (spawning.rules.iter().filter(|rule| rule.category == index))
                .map(|rule| u32::from(rule.def.group.1))
                .max();
            if !ready || taken || room < largest.unwrap_or(0) {
                return None;
            }
            *searched = true;
            // The draw is the same every time: what a whole budget does not find, no later
            // search would.
            let mut budget = Budget::default();
            let group =
                self.settler_group((index, pos, fresh), room, (loader, &mut own, &mut budget));
            match group {
                Ok(group) => groups.extend(group),
                Err(No::NotNow) => return None,
                Err(No::Never | No::Refuge | No::Spent) => {}
            }
        }
        Some(groups)
    }

    fn settler_group(
        &self,
        (category, pos, fresh): (usize, ColumnPos, bool),
        room: u32,
        (loader, rng, budget): super::place::Means<'_, '_>,
    ) -> Result<Option<Group>, No> {
        let Some(top) = loader.column(pos).map(top_of) else {
            return Err(No::NotNow);
        };
        let spawning = &self.rules.spawning;
        for _ in 0..TRIES {
            let inside = |rng: &mut Rng| i32::from(rng.count((0, SECTION_SIZE as u16 - 1)));
            let low = corner(pos);
            let cell = BlockPos::new(low.x + inside(rng), top, low.z + inside(rng));
            let rules = spawning
                .rules
                .iter()
                .filter(|rule| rule.category == category);
            let Some(rule): Option<&SpawnRule> = self.draw_rule(rules, cell, loader, rng) else {
                continue;
            };
            let want = Want {
                rule,
                near: rule.def.distance.0,
                far: f64::INFINITY,
                daylight: 1.0,
                // They come to the screen with their land.
                unseen: !fresh,
                luck: 0.0,
            };
            match self.group_at(&want, (cell, DOWN), room, (loader, rng, budget)) {
                Ok(places) => {
                    let kind = rule.kind;
                    return Ok(Some(Group { kind, places }));
                }
                Err(No::Never) => {}
                Err(no) => return Err(no),
            }
        }
        Ok(None)
    }
}

fn corner(pos: ColumnPos) -> BlockPos {
    BlockPos::new(pos.x * SECTION_SIZE, 0, pos.z * SECTION_SIZE)
}

/// Just above the highest section with blocks.
fn top_of(column: &strata_core::chunk::Column) -> i32 {
    let sections = column.sections();
    let highest = sections.iter().rposition(|section| !section.is_empty());
    highest.map_or(0, |index| (index as i32 + 1) * SECTION_SIZE)
}

fn salt(pos: ColumnPos) -> u64 {
    (u64::from(pos.x as u32) << 32) | u64::from(pos.z as u32)
}
