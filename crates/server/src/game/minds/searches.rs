//! What all creatures together may look for in a tick, beside lines of sight (`perceive`).

use crate::ecs::Entity;

/// Ways out of a peril looked for in a tick: 0.03 ms each, 0.2 at worst.
const REFUGES: u32 = 8;

#[derive(Default)]
pub struct Searches {
    shelters: u32,
    refuges: u32,
    /// The first who wanted more: it comes first the next time.
    refused: Option<Entity>,
}

impl Searches {
    pub(super) fn of_a_tick() -> Self {
        Self {
            shelters: super::shelter::PER_TICK,
            refuges: REFUGES,
            refused: None,
        }
    }

    pub(super) fn refused(&self) -> Option<Entity> {
        self.refused
    }

    /// Whether `entity` may look at one more place for a shelter.
    pub(super) fn shelter(&mut self, entity: Entity) -> bool {
        take(&mut self.shelters, &mut self.refused, entity)
    }

    /// Whether it may look for a way out.
    pub(super) fn refuge(&mut self, entity: Entity) -> bool {
        take(&mut self.refuges, &mut self.refused, entity)
    }
}

fn take(left: &mut u32, refused: &mut Option<Entity>, entity: Entity) -> bool {
    if *left == 0 {
        refused.get_or_insert(entity);
        return false;
    }
    *left -= 1;
    true
}
