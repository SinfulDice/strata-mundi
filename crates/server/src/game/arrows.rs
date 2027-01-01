//! What becomes of the arrows of the player: planted, they wait to be taken back, as long
//! as an item on the ground would; where they cannot stay, they fall as items. Those of
//! creatures and of creative players break or vanish, and are nobody's.

use super::Game;
use crate::clock::TICKS_PER_SECOND;
use crate::ecs::{Entity, Projectile};
use glam::DVec3;
use strata_core::content::{EntityTypeId, ProjectileDef};
use strata_core::inventory::ItemStack;

/// Ticks before one that has just been planted is taken back.
const SETTLES: u32 = 10;

/// An arrow of the player to save.
#[derive(Debug, Clone, PartialEq)]
pub struct SavedFlight {
    pub kind: EntityTypeId,
    pub at: DVec3,
    pub velocity: DVec3,
    pub damage: f32,
    pub item: ItemStack,
    pub left: Option<u32>,
    pub age: u32,
}

impl Game {
    /// Ticks something planted stays there; 0: it breaks.
    pub(super) fn planted_for(&self, flown: &Projectile, def: &ProjectileDef) -> u32 {
        let second = TICKS_PER_SECOND;
        if flown.item.is_none() {
            return (def.stays * second as f32) as u32;
        }
        let usual = (self.rules.dropped_item_entity()).map_or(0, |(_, def)| def.lifetime);
        match self.item_lifetime.unwrap_or(usual) {
            0 => u32::MAX,
            seconds => seconds.saturating_mul(second),
        }
    }

    /// It cannot stay where it is: what the player may take back falls there.
    pub(super) fn loosen(&mut self, entity: Entity) {
        let fallen = (self.ecs.projectiles.get_mut(entity))
            .and_then(|flown| Some((flown.item.take()?, flown.at)));
        self.remove_projectile(entity);
        if let Some((item, at)) = fallen {
            self.spawn_drop(item, at, DVec3::ZERO);
        }
    }

    /// Room for one more: the oldest planted one goes.
    pub(super) fn drop_oldest_planted(&mut self) -> bool {
        let planted = (self.ecs.projectiles.iter()).filter(|(_, flown)| flown.left.is_some());
        let oldest = planted.min_by_key(|(entity, flown)| (flown.left, *entity));
        let Some((entity, _)) = oldest else {
            return false;
        };
        self.loosen(entity);
        true
    }

    /// The player walks over their planted arrows: they take back what fits.
    pub(super) fn gather_arrows(&mut self) {
        let radius = (self.rules.dropped_item_entity()).map_or(0.0, |(_, def)| def.pickup_radius);
        let Some(body) = self.player_body().copied().filter(|_| self.player_alive()) else {
            return;
        };
        let reach = body.aabb();
        let near: Vec<(Entity, ItemStack)> = (self.ecs.projectiles.iter())
            .filter(|(_, flown)| flown.left.is_some() && flown.age >= SETTLES)
            .filter(|(_, flown)| flown.at.clamp(reach.min, reach.max).distance(flown.at) <= radius)
            .filter_map(|(entity, flown)| Some((entity, flown.item.clone()?)))
            .collect();
        for (entity, stack) in near {
            if self.pick_up_stack(stack).is_none() {
                self.remove_projectile(entity);
            }
        }
    }

    pub fn saved_flights(&self) -> Vec<SavedFlight> {
        (self.ecs.projectiles.iter())
            .filter_map(|(_, flown)| {
                Some(SavedFlight {
                    kind: flown.kind,
                    at: flown.at,
                    velocity: flown.velocity,
                    damage: flown.damage,
                    item: flown.item.clone()?,
                    left: flown.left,
                    age: flown.age,
                })
            })
            .collect()
    }

    pub fn restore_flights(&mut self, flights: Vec<SavedFlight>) {
        for flight in flights {
            let launch = super::projectiles::Launch {
                kind: flight.kind,
                by: self.player,
                from: flight.at,
                velocity: flight.velocity,
                damage: flight.damage,
                power: 1.0,
                item: Some(flight.item.clone()),
            };
            let launched = self.launch(launch);
            match launched.and_then(|entity| self.ecs.projectiles.get_mut(entity)) {
                Some(flown) => (flown.left, flown.age) = (flight.left, flight.age),
                None => self.spawn_drop(flight.item, flight.at, DVec3::ZERO),
            }
        }
    }
}

#[cfg(test)]
#[allow(clippy::unwrap_used)]
#[path = "arrows_tests.rs"]
mod tests;
