//! Who companions fight: those who strike their owner, those the owner strikes, and the
//! dangers near when told to defend. Never their owner, nor anyone with an owner, nor the
//! animals someone raises.

use super::{Game, Order};
use crate::ecs::Entity;
use crate::game::minds::ticks;
use crate::loader::ColumnLoader;
use glam::DVec3;

/// Seconds someone stays a foe, and how far companions are called from, in blocks.
const FEUD: f32 = 10.0;
const CALL: f64 = 32.0;
/// Foes remembered at once, and dangers looked at in a go.
const MOST: usize = 8;
const LOOKS: usize = 4;
/// Blocks farther before one it is after is let go.
const MARGIN: f64 = 4.0;

#[derive(Debug, Clone, Copy)]
pub(super) struct Foe {
    entity: Entity,
    tick: u64,
    /// They or the owner began; or else only a danger near.
    fights: bool,
}

impl Game {
    /// A blow given or taken by an owner calls their companions. Those someone raises are no
    /// foes when struck; one that strikes the owner is, unless it has an owner too.
    pub(in crate::game) fn note_foe(&mut self, victim: Entity, by: Entity) {
        if self.is_attached(victim) || self.is_attached(by) {
            self.trouble();
        }
        let foe = match self.player {
            player if player == victim => by,
            player if player == by => victim,
            _ => return,
        };
        let fair = (self.ecs.mobs.get(foe)).is_some_and(|mob| match foe == by {
            true => !mob.rearing.tame,
            false => !mob.is_kept(),
        });
        if fair {
            self.trouble();
            self.add_foe(foe, true);
        }
    }

    fn trouble(&mut self) {
        let calm = ticks(self.rules.companions.calm);
        self.companions.troubled_until = self.tick + calm;
    }

    pub(in crate::game) fn is_calm(&self) -> bool {
        self.tick >= self.companions.troubled_until
    }

    fn add_foe(&mut self, entity: Entity, fights: bool) {
        let tick = self.tick;
        let foes = &mut self.companions.foes;
        let before = foes.iter().find(|foe| foe.entity == entity).copied();
        foes.retain(|foe| foe.entity != entity);
        if foes.len() >= MOST {
            foes.remove(0);
        }
        foes.push(Foe {
            entity,
            tick,
            fights: fights || before.is_some_and(|foe| foe.fights),
        });
        self.point_out(entity);
    }

    /// Those called know where their foe is.
    pub(super) fn point_out(&mut self, foe: Entity) {
        let Some((known, owner)) = self.known_now(foe).zip(self.owner_place()) else {
            return;
        };
        for pet in self.active_ones() {
            let near = (self.ecs.bodies.get(pet))
                .is_some_and(|body| body.position.distance(owner) <= CALL);
            if !near || !self.is_foe_of(pet, foe) {
                continue;
            }
            if let Some(thoughts) = self.ecs.thoughts.get_mut(pet) {
                thoughts.asleep = None;
                thoughts.known.retain(|known| known.entity != foe);
                thoughts.known.push(known);
            }
        }
    }

    pub(super) fn owner_place(&self) -> Option<DVec3> {
        let there = self.is_there(self.player);
        (self.player_body().filter(|_| there)).map(|body| body.position)
    }

    /// Whether `pet` has to do with `entity`, as it was told.
    pub(in crate::game) fn is_foe_of(&self, pet: Entity, entity: Entity) -> bool {
        let Some(rearing) = self.rearing(pet).filter(|_| self.is_active(pet)) else {
            return false;
        };
        if rearing.target.is_some() {
            return rearing.target == Some(entity);
        }
        let foe = self.companions.foes.iter().find(|foe| foe.entity == entity);
        foe.is_some_and(|foe| {
            let fresh = self.tick.saturating_sub(foe.tick) <= ticks(FEUD);
            fresh && (foe.fights || rearing.order == Order::Defend)
        })
    }

    /// Whether a tame creature leaves someone alone, whatever it feels: `resented` struck
    /// it.
    pub(in crate::game) fn holds_back(
        &self,
        pet: Entity,
        entity: Entity,
        (resented, after): (bool, bool),
    ) -> bool {
        if !self.is_tame(pet) {
            return false;
        }
        if self.ecs.controls.get(entity).is_some() || self.is_tame(entity) {
            return true;
        }
        match self.order_of(pet) {
            Order::StandBack => return true,
            Order::Stay => return !resented,
            _ => {}
        }
        let place = self.ecs.bodies.get(entity).map(|body| body.position);
        let Some((owner, place)) = self.owner_place().zip(place) else {
            return !resented;
        };
        let margin = if after { MARGIN } else { 0.0 };
        owner.distance(place) > self.rules.companions.chase + margin
    }

    /// Those gone are forgotten, and the nearest dangers in sight are looked for when
    /// someone was told to defend.
    pub(super) fn watch_foes(&mut self, loader: &ColumnLoader) {
        let now = self.tick;
        let mut foes = std::mem::take(&mut self.companions.foes);
        foes.retain(|foe| now.saturating_sub(foe.tick) <= ticks(FEUD) && self.is_there(foe.entity));
        self.companions.foes = foes;
        let Some(owner) = self.owner_place().filter(|_| self.monsters) else {
            return;
        };
        let guards = (self.active_ones()).into_iter();
        if !guards
            .into_iter()
            .any(|pet| self.order_of(pet) == Order::Defend)
        {
            return;
        }
        let guard = self.rules.companions.guard;
        let mut near: Vec<(f64, Entity)> = (self.ecs.mobs.iter())
            .filter(|(_, mob)| !mob.rearing.tame)
            .filter(|(_, mob)| self.rules.mob(mob.kind).is_some_and(|def| def.hostile))
            .filter_map(|(entity, _)| {
                let away = self.ecs.bodies.get(entity)?.position.distance(owner);
                (away <= guard).then_some((away, entity))
            })
            .collect();
        near.sort_by(|a, b| a.0.total_cmp(&b.0).then(a.1.cmp(&b.1)));
        for (_, danger) in near.into_iter().take(LOOKS) {
            let eyes = self.player_body().map(|body| body.eyes());
            let body = self.ecs.bodies.get(danger).copied();
            if (eyes.zip(body)).is_some_and(|(eyes, body)| self.shows(loader, eyes, &body)) {
                self.trouble();
                self.add_foe(danger, false);
            }
        }
    }

    /// The last one who struck the owner since this tick.
    #[cfg(any(test, feature = "bench"))]
    pub(in crate::game) fn offender_since(&self, tick: u64) -> Option<Entity> {
        let struck =
            |entity| (self.ecs.mobs.get(entity)).is_some_and(|mob| mob.struck >= Some(tick));
        (self.companions.foes.iter().rev())
            .find(|foe| foe.fights && foe.tick >= tick && !struck(foe.entity))
            .map(|foe| foe.entity)
    }

    /// Who the owner fought last.
    pub(super) fn last_foe(&self) -> Option<Entity> {
        let mut foes = self.companions.foes.iter().rev();
        foes.find(|foe| foe.fights).map(|foe| foe.entity)
    }
}
