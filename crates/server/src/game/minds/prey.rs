//! Hunger: a pack that caught something leaves its prey alone for a good while, so that it
//! does not empty the land.

use super::{Game, ticks};
use crate::ecs::Entity;
use strata_protocol::EntityAction;

/// Its pack eats with it within this many blocks.
const TABLE: f64 = 32.0;

impl Game {
    pub(in crate::game) fn is_hungry(&self, entity: Entity) -> bool {
        (self.ecs.mobs.get(entity)).is_some_and(|mob| mob.age >= mob.sated_until)
    }

    /// It has eaten: `Mind::sated` seconds of peace for its prey.
    pub(in crate::game) fn sate(&mut self, entity: Entity) {
        let kind = self.ecs.mobs.get(entity).map(|mob| mob.kind);
        let mind = kind.and_then(|kind| self.rules.entity(kind)?.mind.as_ref());
        let lasts = mind.map_or(0, |mind| ticks(mind.sated) as u32);
        if let Some(mob) = self.ecs.mobs.get_mut(entity) {
            mob.sated_until = mob.age.saturating_add(lasts);
        }
    }

    /// Prey caught is eaten on the spot, by the whole pack: nothing is left of it.
    /// The player, whatever a pack says, dies as from any blow.
    pub(super) fn devour(&mut self, prey: Entity, by: Entity) -> bool {
        if self.ecs.mobs.get(prey).is_none() {
            return false;
        }
        let kind = self.ecs.mobs.get(by).map(|mob| mob.kind);
        let mind = kind.and_then(|kind| self.rules.entity(kind)?.mind.clone());
        let (Some(mind), Some(at)) = (mind, self.ecs.bodies.get(by).map(|body| body.position))
        else {
            return false;
        };
        let dead = (self.ecs.healths.get(prey)).is_some_and(|health| health.is_dead());
        if !dead || self.is_tame(by) || !self.bonds(&mind, by, prey).prey {
            return false;
        }
        let pack: Vec<Entity> = (self.ecs.mobs.iter())
            .map(|(entity, _)| entity)
            .filter(|&one| {
                let near = |body: &strata_core::physics::Body| body.position.distance(at) <= TABLE;
                one == by
                    || self.bonds(&mind, by, one).kin && self.ecs.bodies.get(one).is_some_and(near)
            })
            .collect();
        pack.into_iter().for_each(|one| self.sate(one));
        self.mob_acted(prey, EntityAction::Die);
        self.remove_mob(prey);
        self.mob_acted(by, EntityAction::Eat);
        true
    }
}
