//! The player's experience: one way in for every source (orbs, ores, furnaces, commands,
//! creatures later) and one way out for every cost (the anvil, magic later).

use super::Game;
use strata_core::cooking::{FURNACE_OUTPUT, FurnaceState};
use strata_core::coords::BlockPos;
use strata_core::experience::{Experience, XpCost, whole_points};
use strata_core::rng::Rng;
use strata_protocol::ExperienceView;

impl Game {
    pub fn experience(&self) -> Experience {
        self.ecs
            .experiences
            .get(self.player)
            .copied()
            .unwrap_or_default()
    }

    /// Replaces the player's experience (a save, a command), within the curve.
    pub fn set_experience(&mut self, mut experience: Experience) {
        experience.points = experience.points.min(self.rules.experience.max_points());
        self.ecs.experiences.insert(self.player, experience);
    }

    /// Points given straight to the player.
    pub fn grant_xp(&mut self, points: u32) {
        let rules = std::sync::Arc::clone(&self.rules.experience);
        if let Some(experience) = self.ecs.experiences.get_mut(self.player) {
            experience.add_points(points, &rules);
        }
    }

    /// In creative everything is free.
    pub fn can_pay_xp(&self, cost: XpCost) -> bool {
        self.is_creative() || self.experience().can_pay(cost, &self.rules.experience)
    }

    /// Takes `cost` if the player has it (nothing in creative); `false` otherwise.
    pub fn pay_xp(&mut self, cost: XpCost) -> bool {
        if self.is_creative() {
            return true;
        }
        let rules = std::sync::Arc::clone(&self.rules.experience);
        self.ecs
            .experiences
            .get_mut(self.player)
            .is_some_and(|experience| experience.pay(cost, &rules))
    }

    pub(super) fn experience_view(&self) -> ExperienceView {
        let progress = self.experience().progress(&self.rules.experience);
        ExperienceView {
            level: progress.level,
            points: self.experience().points,
            progress: (progress.fraction() * 100.0).floor() / 100.0,
        }
    }

    /// Results taken out of the furnace at `pos` (`before` then `after` in its output):
    /// the player gets their share of the experience it stored, all of it once emptied.
    pub(super) fn furnace_output_taken(&mut self, pos: BlockPos, before: u16, after: u16) {
        if after >= before {
            return;
        }
        let seed = self.loot_seed(pos);
        let Some(state) = (self.block_entities.get_mut(&pos)).and_then(|e| e.furnace.as_mut())
        else {
            return;
        };
        let share = if after == 0 {
            state.experience
        } else {
            state.experience * f32::from(before - after) / f32::from(before)
        };
        state.experience = (state.experience - share).max(0.0);
        let points = whole_points(share, Rng::new(seed).unit());
        self.grant_xp(points);
    }

    /// A furnace broken leaves the experience it stored as orbs.
    pub(super) fn spill_furnace_xp(&mut self, furnace: Option<&FurnaceState>, pos: BlockPos) {
        let stored = furnace.map_or(0.0, |f| f.experience);
        let points = whole_points(stored, Rng::new(self.loot_seed(pos)).unit());
        self.spawn_xp(points, super::containers::block_centre(pos));
    }

    /// The output count of the furnace at `pos`, if it is one.
    pub(super) fn furnace_output(&self, pos: BlockPos) -> Option<u16> {
        let entity = self.block_entities.get(&pos)?;
        entity.furnace.as_ref()?;
        Some(entity.container.get(FURNACE_OUTPUT).map_or(0, |s| s.count))
    }
}
