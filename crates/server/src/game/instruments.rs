//! A compass is turned toward a kind of landmark (the choice is kept in the item).

use super::Game;
use super::landmarks::{BED, SPAWN};
use strata_core::book::set_compass_target;
use strata_core::content::Instrument;
use strata_core::id::Identifier;
use strata_core::inventory::OFFHAND;

impl Game {
    /// The compass in `slot` (the hand or the off hand) points to `target` from now on;
    /// anything else is ignored.
    pub(super) fn turn_compass(&mut self, slot: u16, target: Identifier) {
        let slot = usize::from(slot);
        let known = [SPAWN, BED]
            .into_iter()
            .any(|(space, name)| target.namespace() == space && target.name() == name);
        let in_hand = slot == self.selected() || slot == OFFHAND;
        if !known || !in_hand {
            return;
        }
        let held = (self.ecs.inventories.get(self.player))
            .and_then(|inventory| inventory.slots.get(slot))
            .map(|stack| stack.item);
        let compass = held.and_then(|item| self.rules.items().get(item)?.utility.instrument);
        if compass != Some(Instrument::Compass) {
            return;
        }
        self.with_inventory(|inventory, _| {
            if let Some(Some(stack)) = inventory.slots.slots.get_mut(slot) {
                set_compass_target(&mut stack.data, target);
            }
        });
    }
}
