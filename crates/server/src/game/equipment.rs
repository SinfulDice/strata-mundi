//! What the player wears, each tick: armour slows, and equipment gives its movement
//! abilities (double jump, dash, climbing) unless the world turns them off. Worked out
//! again only when a worn slot changes (`WornCache`). Hits wear the armour.

use super::Game;
use std::collections::BTreeSet;
use std::sync::Arc;
use strata_core::inventory::{ARMOR, wear_slot, worn_slots};
use strata_core::physics::Mobility;
use strata_core::worn::{Equipment, worn_stats};

impl Game {
    /// The armour, accessories and set bonuses worn, and the abilities they give.
    pub fn equipment(&self) -> Arc<Equipment> {
        let Some(inventory) = self.ecs.inventories.get(self.player) else {
            return Arc::default();
        };
        let compute = || {
            let worn = worn_slots().filter_map(|slot| {
                let stack = inventory.slots.get(slot)?;
                Some((stack, self.slot_stats(slot, stack)))
            });
            worn_stats(worn, self.rules.items(), &self.rules.worn)
        };
        self.worn_cache.get(inventory, compute, &self.rules.worn)
    }

    pub(super) fn apply_equipment(&mut self) {
        let equipment = self.equipment();
        let speed = self.movement_speed(self.player) * self.draw_pace();
        let held = self.is_rooted(self.player);
        if let Some(control) = self.ecs.controls.get_mut(self.player) {
            let movement = &mut control.movement;
            movement.speed = f64::from(speed);
            movement.held = held;
            movement.mobility = if movement.gear_mobility {
                equipment.mobility
            } else {
                Mobility::default()
            };
        }
    }

    /// Survival: a hit of `amount` that armour lessens wears every armour piece worn.
    pub(super) fn wear_armor(&mut self, amount: f32) {
        if self.is_creative() {
            return;
        }
        let uses = self.rules.survival.rules.armor.wear(amount);
        if !self.all_stats_known() {
            let worn: BTreeSet<_> = (self.ecs.inventories.get(self.player).into_iter())
                .flat_map(|inventory| ARMOR.filter_map(|slot| inventory.slots.get(slot)))
                .filter(|stack| !stack.is_broken())
                .map(|stack| stack.item)
                .collect();
            self.count_uses(worn);
        }
        let mode = self.durability;
        self.with_inventory(|inventory, rules| {
            for slot in ARMOR {
                let armour = (inventory.slots.get(slot))
                    .and_then(|stack| rules.items().get(stack.item))
                    .is_some_and(|item| item.gear.armor.is_some());
                if armour {
                    wear_slot(&mut inventory.slots.slots[slot], uses, mode);
                }
            }
        });
    }

    /// World option: equipment may give movement abilities.
    pub fn set_gear_mobility(&mut self, allowed: bool) {
        if let Some(control) = self.ecs.controls.get_mut(self.player) {
            control.movement.gear_mobility = allowed;
        }
    }
}
