//! Death, as in Minecraft: at 0 health the player drops everything they carry (or it goes
//! into a gravestone, or stays with them: world option), their experience too, and waits
//! on the death screen; coming back puts them at their bed or the world's spawn point
//! with full gauges.

use super::Game;
use crate::loader::ColumnLoader;
use glam::DVec3;
use strata_core::coords::BlockPos;
use strata_core::inventory::ItemStack;
use strata_core::rng::Rng;
use strata_core::survival::{DeathItems, Health, Needs, StatusEffects, death_message_key};
use strata_core::updates::BlockChange;
use strata_protocol::{DeathView, ServerMessage};

/// Speed of the items springing out of a body, in blocks per tick.
const SPILL_SPEED: f64 = 0.15;

impl Game {
    /// World option: what becomes of the belongings at death.
    pub fn set_death_items(&mut self, mode: DeathItems) {
        self.death_items = mode;
    }

    /// World option: one life only.
    pub fn set_hardcore(&mut self, hardcore: bool) {
        self.hardcore = hardcore;
    }

    /// The death screen is up: the player neither moves nor acts until they respawn.
    pub fn is_dead(&self) -> bool {
        self.dead.is_some()
    }

    /// Dies once health reaches 0 (survival only); returns the blocks changed (a
    /// gravestone).
    pub(super) fn death_check(&mut self, loader: &mut ColumnLoader) -> Vec<BlockChange> {
        let mut changes = Vec::new();
        let at_zero = (self.ecs.healths.get(self.player)).is_some_and(Health::is_dead);
        if at_zero && !self.is_dead() {
            self.die(loader, &mut changes);
        }
        changes
    }

    fn die(&mut self, loader: &mut ColumnLoader, changes: &mut Vec<BlockChange>) {
        let left = self.with_window(loader, |window, rules| window.close(rules));
        self.close_container();
        self.reset_craft();
        self.leave_mount(self.player);
        self.wake_up();
        self.stop_break();
        if let Some(control) = self.ecs.controls.get_mut(self.player) {
            control.using = None;
            control.pending.clear();
        }
        let position = self.player_body().map_or(self.spawn, |body| body.position);
        let score = self.experience(self.player).points;
        let (tomb, items) = self.leave_belongings(loader, left, position, changes);
        let view = DeathView {
            message: self.death_message(),
            cause: self.last_harm.clone(),
            score,
            position: position.to_array(),
            items,
            tomb,
            hardcore: self.hardcore,
        };
        self.count("deaths", 1);
        if self.hardcore {
            // Locked at once and saved at once: quitting now cannot undo the death.
            self.locked = true;
            self.save_due = true;
            self.send_statistics();
        }
        self.messages
            .push(ServerMessage::Died(Box::new(view.clone())));
        self.dead = Some(view);
    }

    /// Drops, buries or keeps what the player carries; returns the gravestone and what
    /// was done.
    fn leave_belongings(
        &mut self,
        loader: &mut ColumnLoader,
        left: Vec<ItemStack>,
        position: DVec3,
        changes: &mut Vec<BlockChange>,
    ) -> (Option<BlockPos>, DeathItems) {
        match self.death_items {
            DeathItems::Keep => {
                self.give_back(left);
                (None, DeathItems::Keep)
            }
            DeathItems::Tomb => match self.bury(loader, left, position, changes) {
                Ok(tomb) => (tomb, DeathItems::Tomb),
                Err(left) => {
                    self.spill_everything(left, position);
                    (None, DeathItems::Drop)
                }
            },
            DeathItems::Drop => {
                self.spill_everything(left, position);
                (None, DeathItems::Drop)
            }
        }
    }

    /// Every slot, the extra stacks and the experience fall around the body.
    fn spill_everything(&mut self, extra: Vec<ItemStack>, position: DVec3) {
        let stacks = self
            .with_inventory(|inventory, _| {
                let mut all = inventory.slots.drain();
                all.extend(inventory.cursor.take());
                all
            })
            .unwrap_or_default();
        let at = above_the_void(position);
        self.spill(stacks.into_iter().chain(extra), at);
        let experience = self.experience(self.player);
        let points = experience.death_drop(&self.rules.experience);
        self.set_experience(self.player, Default::default());
        let delay = self
            .rules
            .dropped_item_entity()
            .map_or(0, |(_, def)| def.pickup_delay);
        self.spawn_xp_after(points, at + DVec3::Y * 0.5, delay);
    }

    /// Stacks springing out of `at` in every direction, picked up after the usual delay.
    pub(super) fn spill(&mut self, stacks: impl IntoIterator<Item = ItemStack>, at: DVec3) {
        let delay = self
            .rules
            .dropped_item_entity()
            .map(|(_, def)| def.pickup_delay);
        let mut rng = Rng::new(self.loot_seed ^ self.tick.rotate_left(29));
        for stack in stacks {
            let angle = f64::from(rng.unit()) * std::f64::consts::TAU;
            let speed = SPILL_SPEED * f64::from(rng.range((0.3, 1.0)));
            let push = DVec3::new(angle.cos() * speed, 0.2, angle.sin() * speed);
            let body = strata_core::physics::ItemBody::at(at + DVec3::Y * 0.5, push);
            self.spawn_drop_aged(stack, body, 0, delay);
        }
    }

    /// One of the messages of the last harm taken, at random.
    fn death_message(&self) -> String {
        let (cause, count) = (self.rules.survival).death_messages(self.last_harm.as_ref());
        let mut rng = Rng::new(self.loot_seed ^ self.tick.wrapping_mul(0x9E37));
        let variant = u8::try_from(rng.count((1, u16::from(count)))).unwrap_or(1);
        death_message_key(cause.as_ref(), variant)
    }

    /// Back from the death screen at the bed (or the world's spawn point), with full
    /// gauges. In hardcore the world is locked instead: the player stays where they
    /// fell, as a spectator for good.
    pub fn respawn(&mut self, loader: &ColumnLoader) -> bool {
        if !self.is_dead() {
            return false;
        }
        self.dead = None;
        self.last_harm = None;
        self.arriving = true;
        if self.hardcore {
            self.restore_gauges();
            self.lock();
            self.messages.push(ServerMessage::Respawned);
            return true;
        }
        let spawn = self.respawn_point(loader);
        if let Some(body) = self.ecs.bodies.get_mut(self.player) {
            body.position = spawn;
            body.velocity = DVec3::ZERO;
            body.flying = false;
        }
        self.restore_gauges();
        self.messages.push(ServerMessage::Respawned);
        true
    }

    fn restore_gauges(&mut self) {
        let rules = &self.rules.survival.rules;
        let max = (self.ecs.healths.get(self.player)).map_or(rules.health.max, |h| h.max);
        self.ecs.healths.insert(self.player, Health::full(max));
        self.ecs.needs.insert(self.player, Needs::full(rules));
        let effects = StatusEffects::default();
        self.ecs.effects.insert(self.player, effects);
        self.fresh_temperature(self.player);
        if let Some(control) = self.ecs.controls.get_mut(self.player) {
            control.exertion = Default::default();
            control.fallen = 0.0;
        }
    }

    /// The death in progress, for a save made while the death screen is up.
    pub fn death(&self) -> Option<&DeathView> {
        self.dead.as_ref()
    }

    /// A save made on the death screen: the player is still dead when the world opens.
    pub fn restore_death(&mut self, death: DeathView) {
        self.messages
            .push(ServerMessage::Died(Box::new(death.clone())));
        self.dead = Some(death);
    }
}

/// Belongings of a body fallen out of the world are left at its lowest point instead.
fn above_the_void(position: DVec3) -> DVec3 {
    DVec3::new(position.x, position.y.max(1.0), position.z)
}
