//! The light on someone, looked for once for each place where they are.

use super::Game;
use crate::ecs::Entity;
use crate::loader::ColumnLoader;
use std::collections::HashMap;
use strata_core::coords::BlockPos;
use strata_core::light::glimpse;

/// Ticks the light of a place is taken as unchanged.
const LASTS: u64 = 40;

/// The light of places lately looked at.
#[derive(Debug, Default)]
pub struct Glimpses {
    places: HashMap<BlockPos, (u64, f64)>,
    /// The first creature refused a look or a search, on even then odd ticks.
    pub(super) unseeing: [Option<Entity>; 2],
}

impl Game {
    /// 0 to 15, and whether it had to be looked for. What they hold lights them too.
    pub(super) fn light_on(&mut self, entity: Entity, loader: &ColumnLoader) -> (f64, bool) {
        let Some(eyes) = self.ecs.bodies.get(entity).map(|body| body.eyes()) else {
            return (0.0, false);
        };
        let held = (self.ecs.inventories.get(entity)).and_then(|inventory| {
            let item = self.rules.items().get(inventory.selected_stack()?.item)?;
            item.utility.held_light
        });
        let held = f64::from(held.unwrap_or(0));
        let cell = eyes.floor().as_ivec3();
        let cell = BlockPos::new(cell.x, cell.y, cell.z);
        let now = self.tick;
        if let Some((_, light)) = self.glimpses.places.get(&cell) {
            return (light.max(held), false);
        }
        let daylight = f64::from(self.daylight);
        let light = glimpse(cell, &self.rules.lights, daylight, |pos| loader.block(pos));
        self.glimpses.places.insert(cell, (now, light));
        (light.max(held), true)
    }

    pub(super) fn forget_glimpses(&mut self) {
        let now = self.tick;
        if !now.is_multiple_of(LASTS / 2) {
            return;
        }
        (self.glimpses.places).retain(|_, (tick, _)| now.saturating_sub(*tick) < LASTS);
    }
}
