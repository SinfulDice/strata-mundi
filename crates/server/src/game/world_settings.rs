//! World options the game follows: liquids, fire, structural integrity, the seed.

use super::Game;
use strata_core::dimension::DimensionId;
use strata_core::updates::{FireSettings, FluidSettings};
use strata_protocol::ServerMessage;

impl Game {
    pub fn set_fluid_settings(&mut self, settings: FluidSettings) {
        self.updates.set_settings(settings);
    }

    pub fn set_fire_settings(&mut self, settings: FireSettings) {
        self.updates.set_fire_settings(settings);
    }

    pub fn set_structure_settings(&mut self, settings: strata_core::structure::StructureSettings) {
        let told = |s: strata_core::structure::StructureSettings| s.enabled.then_some(s.radius);
        let changed = told(settings) != told(self.updates.structure_settings());
        self.updates.set_structure_settings(settings);
        if changed {
            self.send_structure();
        }
    }

    /// Tells the client whether blocks fall in this world, and how far around a change
    /// they are looked at (on arrival and on change).
    pub fn send_structure(&mut self) {
        let settings = self.updates.structure_settings();
        let told = settings.enabled.then_some(settings.radius);
        self.messages.push(ServerMessage::StructuralIntegrity(told));
    }

    pub fn set_world_seed(&mut self, seed: u64, dimension: &DimensionId) {
        self.updates.set_seed(seed, dimension);
        self.dimension = Some(dimension.0.clone());
        self.landmarks_stale = true;
        let dimension = strata_core::hash::fnv1a(dimension.0.to_string().as_bytes());
        self.loot_seed = seed ^ dimension.rotate_left(17);
    }
}
