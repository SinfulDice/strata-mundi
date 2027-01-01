//! Where the next group of a category comes around the player, and of which species.

use super::place::{No, Want};
use super::roof::Plan;
use super::{ABOVE, Budget, DOWN, Game, Group, TRIES};
use crate::loader::ColumnLoader;
use glam::{DVec3, IVec3};
use strata_core::coords::{BlockPos, SECTION_SIZE};
use strata_core::rng::Rng;
use strata_core::spawning::SpawnRule;

impl Game {
    /// Looks for a place around the player: the draw of the tick, whatever came before.
    pub(super) fn wave(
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
            let luck = match in_room {
                true => room_luck,
                false => rng.unit() * wildest,
            };
            let want = |rule| self.want(rule, plan, in_room, luck);
            let from = (cell, if in_room { SECTION_SIZE } else { DOWN });
            let mut found = self.group_at(&want(rule), from, plan.room, (loader, &mut rng, budget));
            let mut drawn = rule;
            // No cave there: those who live anywhere must not lose their turn to it.
            if rule.def.caves && matches!(found, Err(No::Never)) {
                let anywhere = (rules.iter().copied()).filter(|rule| !rule.def.caves);
                if let Some(other) = self.draw_rule(anywhere, cell, loader, &mut rng) {
                    drawn = other;
                    found =
                        self.group_at(&want(other), from, plan.room, (loader, &mut rng, budget));
                }
            }
            match found {
                Ok(places) => return Ok(Group::new(drawn, places)),
                Err(No::Refuge) if in_room => kept_away = true,
                Err(no @ (No::Spent | No::Refuge)) => return Err(no),
                Err(No::Never | No::NotNow) => {}
            }
        }
        Err(if kept_away { No::Refuge } else { No::Never })
    }

    fn want<'a>(&self, rule: &'a SpawnRule, plan: &Plan, in_room: bool, luck: f32) -> Want<'a> {
        Want {
            rule,
            near: rule.def.distance.0,
            far: rule.def.distance.1,
            daylight: self.daylight,
            unseen: true,
            waits: false,
            covered: plan.side,
            in_room,
            across: plan.across,
            luck,
        }
    }

    /// One of the rules that hold in the dimension and the biome of a place, by weight.
    pub(super) fn draw_rule<'a>(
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
}

/// Somewhere at the top of one of these sections.
fn within(sections: &[IVec3], rng: &mut Rng) -> Option<IVec3> {
    let last = u16::try_from(sections.len().checked_sub(1)?).unwrap_or(u16::MAX);
    let low = sections.get(usize::from(rng.count((0, last))))?;
    let mut inside = || i32::from(rng.count((0, SECTION_SIZE as u16 - 1)));
    Some(*low + IVec3::new(inside(), SECTION_SIZE - 1, inside()))
}
