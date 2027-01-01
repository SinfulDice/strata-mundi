//! The player's bow: drawn while the use button is held, it shoots when let go, the harder
//! the longer it was drawn. Anything else the hand does lowers it, and nothing is spent.

use super::Game;
use super::projectiles::Launch;
use crate::ecs::Using;
use glam::DVec3;
use std::sync::Arc;
use strata_core::bag::{AmmoPlace, find_ammo, take_ammo};
use strata_core::content::{Ammo, Bow, ItemId};
use strata_core::inventory::ItemStack;
use strata_core::mind::Noise;
use strata_protocol::WorldAction;

/// Uses one shot takes.
const WEAR: u16 = 1;

impl Game {
    fn bow_of(&self, item: ItemId) -> Option<Bow> {
        self.rules.items().get(item)?.bow.clone()
    }

    fn bow_in_use(&self) -> Option<(Using, Bow)> {
        let using = self.ecs.controls.get(self.player)?.using?;
        Some((using, self.bow_of(using.item)?))
    }

    /// Starts drawing the bow in hand, if there is something to shoot.
    pub(super) fn start_draw(&mut self, item: ItemId, slot: usize) -> bool {
        let Some(bow) = self.bow_of(item) else {
            return false;
        };
        let broken = (self.ecs.inventories.get(self.player))
            .and_then(|inventory| inventory.slots.get(slot))
            .is_none_or(ItemStack::is_broken);
        let using = Using {
            item,
            slot,
            started: self.tick,
            needed: bow.def.ticks(),
        };
        if !broken
            && self.next_ammo(item).is_some()
            && let Some(control) = self.ecs.controls.get_mut(self.player)
        {
            control.using = Some(using);
        }
        true
    }

    /// What the bow would shoot now, and where it comes from. In creative there is always
    /// something.
    fn next_ammo(&self, bow: ItemId) -> Option<(Option<AmmoPlace>, ItemStack, Ammo)> {
        let wanted = self.rules.quivers.get(&bow)?;
        let inventory = self.ecs.inventories.get(self.player)?;
        let found = find_ammo(&inventory.slots, wanted, &self.rules.bags);
        let (place, stack) = match (found, self.is_creative()) {
            (Some((place, stack)), creative) => ((!creative).then_some(place), stack),
            (None, true) => (None, ItemStack::new(*wanted.first()?, 1, &self.rules)),
            (None, false) => return None,
        };
        let ammo = self.rules.items().get(stack.item)?.ammo?;
        Some((place, stack, ammo))
    }

    /// The use button was let go: a bow drawn enough shoots.
    pub(super) fn release_use(&mut self) {
        let drawn = self.bow_in_use();
        self.stop_use();
        let Some((using, bow)) = drawn else {
            return;
        };
        let since = self.tick.saturating_sub(using.started) as f32;
        let held = self.held_item() == Some(using.item) && self.selected() == using.slot;
        if let Some(strength) =
            (bow.def.shot(since / f32::from(using.needed))).filter(|_| held && self.player_alive())
        {
            self.shoot_bow(&bow, using.item, strength);
        }
    }

    fn shoot_bow(&mut self, bow: &Bow, item: ItemId, strength: f32) {
        let (Some((place, _, ammo)), Some(body)) = (self.next_ammo(item), self.player_body())
        else {
            return;
        };
        let from = body.eyes();
        let damage = (self.held_stats()).and_then(|(_, stats)| stats.shot);
        let damage = (damage.unwrap_or(bow.def.damage) + ammo.damage) * strength;
        let velocity = self.aim(bow, strength);
        let launched = self.launch(Launch {
            kind: ammo.projectile,
            by: self.player,
            from,
            velocity,
            damage,
            power: strength,
            item: None,
        });
        let Some(arrow) = launched else {
            return;
        };
        if let Some(place) = place {
            let taken = self.take_ammo_from(place);
            if taken.is_none() {
                return self.remove_projectile(arrow);
            }
            if let Some(flown) = self.ecs.projectiles.get_mut(arrow) {
                flown.item = taken;
            }
        }
        if let Some(control) = self.ecs.controls.get_mut(self.player) {
            control.exertion.attacks = control.exertion.attacks.saturating_add(1);
        }
        self.make_noise(Noise::Blow, from, self.player);
        self.count("arrows_shot", 1);
        self.wear_held(WEAR);
    }

    /// Where the player looks, less surely with a bow hardly drawn.
    fn aim(&self, bow: &Bow, strength: f32) -> DVec3 {
        let mut chance = self.chance(self.player, 21);
        let off = (bow.def.spread * (1.0 - strength)).to_radians();
        let mut aside = || f64::from(chance.signed() * off);
        let aside = DVec3::new(aside(), aside(), aside());
        let speed = bow.def.speed * f64::from(strength);
        (self.look_direction() + aside).normalize_or_zero() * speed
    }

    fn take_ammo_from(&mut self, place: AmmoPlace) -> Option<ItemStack> {
        let bags = Arc::clone(&self.rules.bags);
        let inventory = self.ecs.inventories.get_mut(self.player)?;
        let taken = take_ammo(&mut inventory.slots, place, &bags);
        self.inventory_changed();
        self.open_bag_follows();
        taken
    }

    /// The hand does something else: the bow comes down without shooting.
    pub(super) fn lower_bow_for(&mut self, action: WorldAction) {
        let same = matches!(
            action,
            WorldAction::StartUse { .. } | WorldAction::StopUse | WorldAction::StopBreak
        );
        if !same && self.bow_in_use().is_some() {
            self.stop_use();
        }
    }

    /// Share of the walking speed left while a bow is drawn. The client counts it itself.
    pub(super) fn draw_pace(&self) -> f32 {
        self.bow_in_use().map_or(1.0, |(_, bow)| bow.def.pace)
    }
}

#[cfg(test)]
#[allow(clippy::unwrap_used)]
#[path = "archery_tests.rs"]
pub(super) mod tests;
