//! The player's experience: one way in for every source (orbs, ores, furnaces, commands,
//! creatures later) and one way out for every cost (the anvil, magic later).

use super::Game;
use crate::ecs::Entity;
use std::sync::Arc;
use strata_core::content::ItemId;
use strata_core::cooking::{FURNACE_OUTPUT, FurnaceState};
use strata_core::coords::BlockPos;
use strata_core::experience::{Experience, XpCost, whole_points};
use strata_core::rng::Rng;
use strata_protocol::ExperienceView;

impl Game {
    /// The experience of `entity` (none if it has no such component).
    pub fn experience(&self, entity: Entity) -> Experience {
        self.ecs
            .experiences
            .get(entity)
            .copied()
            .unwrap_or_default()
    }

    /// Replaces the experience of `entity` (a save, a command), within the curve.
    pub fn set_experience(&mut self, entity: Entity, mut experience: Experience) {
        experience.points = experience.points.min(self.rules.experience.max_points());
        self.ecs.experiences.insert(entity, experience);
    }

    /// Points given straight to `entity`, if it gathers experience.
    pub fn grant_xp(&mut self, entity: Entity, points: u32) {
        let rules = Arc::clone(&self.rules.experience);
        if let Some(experience) = self.ecs.experiences.get_mut(entity) {
            experience.add_points(points, &rules);
        }
    }

    /// In creative everything is free.
    pub fn can_pay_xp(&self, entity: Entity, cost: XpCost) -> bool {
        self.is_creative_entity(entity)
            || self
                .experience(entity)
                .can_pay(cost, &self.rules.experience)
    }

    /// Takes `cost` from `entity` if it has it (nothing in creative); `false` otherwise,
    /// and then nothing is taken.
    #[must_use]
    pub fn pay_xp(&mut self, entity: Entity, cost: XpCost) -> bool {
        if self.is_creative_entity(entity) {
            return true;
        }
        let rules = Arc::clone(&self.rules.experience);
        self.ecs
            .experiences
            .get_mut(entity)
            .is_some_and(|experience| experience.pay(cost, &rules))
    }

    pub(super) fn experience_view(&self) -> ExperienceView {
        let experience = self.experience(self.player);
        let progress = experience.progress(&self.rules.experience);
        ExperienceView {
            level: progress.level,
            points: experience.points,
            progress: progress.fraction(),
        }
    }

    /// Results taken out of the furnace at `pos` (`before` then `after` in its output):
    /// the player gets the whole points of their share of the experience it stored, the
    /// fraction staying in the furnace; emptying the output gives the rest, rounded.
    pub(super) fn furnace_output_taken(&mut self, pos: BlockPos, before: u16, after: u16) {
        if after >= before {
            return;
        }
        let Some(state) = (self.block_entities.get_mut(&pos)).and_then(|e| e.furnace.as_mut())
        else {
            return;
        };
        let points = if after == 0 {
            state.experience.max(0.0).round()
        } else {
            (state.experience * f32::from(before - after) / f32::from(before)).floor()
        };
        state.experience = if after == 0 {
            0.0
        } else {
            (state.experience - points).max(0.0)
        };
        let points = points.clamp(0.0, u32::MAX as f32) as u32;
        self.grant_xp(self.player, points);
    }

    /// A furnace broken leaves the experience it stored as orbs.
    pub(super) fn spill_furnace_xp(&mut self, furnace: Option<&FurnaceState>, pos: BlockPos) {
        let stored = furnace.map_or(0.0, |f| f.experience);
        let points = whole_points(stored, Rng::new(self.loot_seed(pos)).unit());
        self.spawn_xp(points, super::containers::block_centre(pos));
    }

    /// The item in the output of the furnace at `pos`, if any.
    pub(super) fn furnace_output_item(&self, pos: BlockPos) -> Option<ItemId> {
        let entity = self.block_entities.get(&pos)?;
        entity.furnace.as_ref()?;
        entity.container.get(FURNACE_OUTPUT).map(|s| s.item)
    }

    /// The output count of the furnace at `pos`, if it is one.
    pub(super) fn furnace_output(&self, pos: BlockPos) -> Option<u16> {
        let entity = self.block_entities.get(&pos)?;
        entity.furnace.as_ref()?;
        Some(entity.container.get(FURNACE_OUTPUT).map_or(0, |s| s.count))
    }
}
