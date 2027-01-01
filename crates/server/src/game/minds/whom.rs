//! Who a creature has to do with, and what blows make of its feelings.

use super::{Game, Me, ticks};
use crate::ecs::{Entity, Known, Offence, Thoughts};
use strata_core::mind::{Bonds, Mind, Who};
use strata_core::survival::Health;
use strata_protocol::GameMode;

/// How many blocks nearer another must be to take the place of who it is after.
const LOYALTY: f64 = 4.0;
/// Someone hidden counts as this much farther.
const HIDDEN: f64 = 16.0;

impl Game {
    /// Someone there to be perceived: alive, and no spectator.
    pub(in crate::game) fn is_there(&self, entity: Entity) -> bool {
        let alive = (self.ecs.healths.get(entity)).is_some_and(|health: &Health| !health.is_dead());
        let hidden = (self.ecs.controls.get(entity))
            .is_some_and(|control| control.mode == GameMode::Spectator || self.is_dead());
        alive && !hidden && self.ecs.bodies.get(entity).is_some()
    }

    fn may_attack(&self, entity: Entity, resented: bool) -> bool {
        match self.ecs.controls.get(entity) {
            Some(control) => {
                let ready = !self.arriving && self.tick >= self.settled_from;
                ready && !control.mode.invulnerable() && (self.monsters || resented)
            }
            None => true,
        }
    }

    /// What `me`, whose mind this is, feels about someone. A tame one is feared and hunted by
    /// nobody, and its wild kin are strangers.
    pub(super) fn bonds(&self, mind: &Mind, me: Entity, entity: Entity) -> Bonds {
        if self.ecs.controls.get(entity).is_some() {
            return match self.owner_of(me) == Some(entity) {
                true => Bonds::default(),
                false => mind.player,
            };
        }
        let mob = self.ecs.mobs.get(entity);
        let bonds = mob.and_then(|mob| mind.others.get(&mob.kind));
        let bonds = bonds.copied().unwrap_or_default();
        let tame = self.is_tame(entity);
        Bonds {
            prey: bonds.prey && !tame,
            fear: bonds.fear && !tame,
            kin: bonds.kin && tame == self.is_tame(me),
            ..bonds
        }
    }

    pub(in crate::game) fn is_wronged_by(&self, entity: Entity, by: Entity) -> bool {
        let kind = self.ecs.mobs.get(entity).map(|mob| mob.kind);
        let mind = kind.and_then(|kind| self.rules.entity(kind)?.mind.as_ref());
        (mind.zip(self.ecs.thoughts.get(entity)))
            .is_some_and(|(mind, thoughts)| self.resents(mind, thoughts, by))
    }

    pub(super) fn resents(&self, mind: &Mind, thoughts: &Thoughts, entity: Entity) -> bool {
        thoughts.offence.is_some_and(|offence| {
            offence.by == entity && self.tick.saturating_sub(offence.tick) <= ticks(mind.grudge)
        })
    }

    /// Who it had better not forget: 0 for who struck it, and so on.
    pub(super) fn importance(
        &self,
        me: &Me,
        mind: &Mind,
        thoughts: &Thoughts,
        entity: Entity,
    ) -> u8 {
        let bonds = self.bonds(mind, me.entity, entity);
        let provokes = thoughts.provoker(self.tick) == Some(entity);
        let ranks = [
            provokes || self.is_foe_of(me.entity, entity) || self.resents(mind, thoughts, entity),
            bonds.enemy,
            bonds.prey,
            bonds.fear,
            entity == self.player,
            !bonds.kin,
        ];
        ranks.iter().position(|&rank| rank).unwrap_or(ranks.len()) as u8
    }

    /// Whether someone holds what `eater` eats.
    fn feeds(&self, entity: Entity, eater: Entity) -> bool {
        let held = (self.ecs.inventories.get(entity)).and_then(|i| i.selected_stack());
        (self.livestock_of(eater).zip(held)).is_some_and(|(kind, held)| {
            let wins =
                (kind.taming.as_ref()).is_some_and(|taming| taming.eats.contains(&held.item));
            kind.eats.contains(&held.item) || wins
        })
    }

    pub(super) fn is_one(
        &self,
        me: &Me,
        mind: &Mind,
        thoughts: &Thoughts,
        entity: Entity,
        who: Who,
    ) -> bool {
        let bonds = self.bonds(mind, me.entity, entity);
        match who {
            Who::Player => self.ecs.controls.get(entity).is_some(),
            Who::Enemies => bonds.enemy,
            Who::Prey => bonds.prey,
            Who::Fears => bonds.fear,
            Who::Kin => bonds.kin,
            Who::Owner => self.owner_of(me.entity) == Some(entity),
            Who::Foe => self.is_foe_of(me.entity, entity),
            Who::Comrade => self.are_comrades(me.entity, entity),
            Who::Feeder => self.feeds(entity, me.entity),
            Who::Stranger => {
                self.ecs.controls.get(entity).is_some()
                    && !self.feeds(entity, me.entity)
                    && !self.leads(entity, me.entity)
            }
            Who::Offender => self.resents(mind, thoughts, entity),
        }
    }

    /// The nearest of those it knows of who is one of `whom`.
    pub(super) fn nearest<'a>(
        &self,
        me: &Me,
        mind: &Mind,
        thoughts: &'a Thoughts,
        whom: &[Who],
    ) -> Option<&'a Known> {
        self.pick(me, thoughts, |known| {
            (whom.iter()).any(|&who| self.is_one(me, mind, thoughts, known.entity, who))
        })
    }

    /// The same, among those it may attack.
    pub(super) fn quarry<'a>(
        &self,
        me: &Me,
        mind: &Mind,
        thoughts: &'a Thoughts,
        whom: &[Who],
    ) -> Option<&'a Known> {
        let provoker = (thoughts.provoker(self.tick)).and_then(|by| thoughts.of(by));
        if provoker.is_some_and(|known| self.is_there(known.entity)) {
            return provoker;
        }
        self.pick(me, thoughts, |known| {
            !self.holds_back(
                me.entity,
                known.entity,
                (
                    self.resents(mind, thoughts, known.entity),
                    me.after == Some(known.entity),
                ),
            ) && self.may_attack(known.entity, self.resents(mind, thoughts, known.entity))
                && (whom.iter()).any(|&who| self.is_one(me, mind, thoughts, known.entity, who))
        })
    }

    fn pick<'a>(
        &self,
        me: &Me,
        thoughts: &'a Thoughts,
        wanted: impl Fn(&Known) -> bool,
    ) -> Option<&'a Known> {
        let rank = |known: &Known| {
            let hidden = if known.visible { 0.0 } else { HIDDEN };
            let loyal = if me.after == Some(known.entity) {
                LOYALTY
            } else {
                0.0
            };
            me.away_from(known.at) + hidden - loyal
        };
        (thoughts.known.iter().filter(|known| wanted(known))).min_by(|a, b| {
            let order = rank(a).total_cmp(&rank(b));
            order.then(a.entity.cmp(&b.entity))
        })
    }

    /// `victim` was struck by `by`: it knows by whom, and so do its kin nearby. A blow
    /// among kin is no offence, unless their mind says so.
    pub(in crate::game) fn offend(&mut self, victim: Entity, by: Entity) {
        self.note_foe(victim, by);
        if self.owner_of(victim) == Some(by) {
            return;
        }
        let place = self.ecs.bodies.get(victim).map(|body| body.position);
        let Some(place) = place.filter(|_| self.ecs.mobs.get(victim).is_some()) else {
            return;
        };
        let forgives = |mind: &Mind, me| !mind.feuds && self.bonds(mind, me, by).kin;
        let rallied: Vec<Entity> = (self.ecs.mobs.iter())
            .filter(|&(entity, mob)| {
                let mind = self.rules.entity(mob.kind).and_then(|s| s.mind.as_ref());
                let near = (self.ecs.bodies.get(entity))
                    .zip(mind)
                    .is_some_and(|(body, mind)| {
                        self.bonds(mind, entity, victim).kin
                            && body.position.distance(place) < mind.rally
                    });
                (entity == victim || near && entity != by)
                    && !mind.is_none_or(|mind| forgives(mind, entity))
            })
            .map(|(entity, _)| entity)
            .collect();
        let Some(culprit) = self.known_now(by) else {
            return;
        };
        let offence = Offence {
            by,
            tick: self.tick,
        };
        for entity in rallied {
            if let Some(thoughts) = self.ecs.thoughts.get_mut(entity) {
                thoughts.offence = Some(offence);
                thoughts.asleep = None;
                thoughts.known.retain(|known| known.entity != by);
                thoughts.known.push(culprit);
            }
        }
    }

    /// Someone as they are, seen.
    pub(in crate::game) fn known_now(&self, entity: Entity) -> Option<Known> {
        let body = self.ecs.bodies.get(entity)?;
        Some(Known {
            entity,
            at: body.position,
            moves: body.velocity,
            perceived: self.tick,
            visible: true,
            by_ear: false,
            looked: self.tick,
        })
    }
}
