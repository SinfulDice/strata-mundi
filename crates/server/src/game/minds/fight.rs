//! Blows and shots: a move that shows first, then what it does if the other is still there.

use super::{Game, Me, ticks};
use crate::ecs::{Entity, Known, Plan, Rearing, Thoughts};
use crate::game::projectiles::Launch;
use crate::loader::ColumnLoader;
use glam::DVec3;
use strata_core::companion_gear::CreatureStat;
use strata_core::mind::{Shot, Strike};
use strata_core::physics::{Aabb, TICK};
use strata_core::raycast::is_barred;
use strata_core::survival::{engine, knockback};
use strata_protocol::EntityAction;

/// Reach given back to a blow that has started.
const LUNGE: f64 = 0.3;

fn gap(a: &Aabb, b: &Aabb) -> f64 {
    let apart = (a.min - b.max).max(b.min - a.max).max(DVec3::ZERO);
    apart.length()
}

impl Game {
    pub(super) fn can_hit(&self, me: &Me, known: &Known, reach: f64) -> bool {
        known.visible && self.is_within(me, known.entity, reach)
    }

    pub(super) fn is_within(&self, me: &Me, target: Entity, reach: f64) -> bool {
        let target = self.ecs.bodies.get(target).map(|body| body.aabb());
        target.is_some_and(|target| gap(&me.body.aabb(), &target) <= reach)
    }

    /// No fence, no glass, no wall between its eyes and the middle or the head of its
    /// target: what stops a body stops its blows.
    pub(super) fn nothing_stops(&self, me: &Me, target: Entity, loader: &ColumnLoader) -> bool {
        let Some(body) = self.ecs.bodies.get(target) else {
            return false;
        };
        let terrain = self.terrain(loader);
        let middle = body.position + DVec3::Y * (body.stature.height / 2.0);
        [middle, body.eyes()]
            .into_iter()
            .any(|aim| !is_barred(&terrain, me.body.eyes(), aim))
    }

    pub(super) fn strike_with(
        &mut self,
        me: &Me,
        (thoughts, plan): (&mut Thoughts, &mut Plan),
        quarry: Option<Known>,
        strike: &Strike,
        loader: &ColumnLoader,
    ) {
        if !self.is_due(thoughts, plan) {
            return;
        }
        let quarry = quarry.filter(|known| {
            self.can_hit(me, known, strike.reach) && self.nothing_stops(me, known.entity, loader)
        });
        let Some(target) = self.swings(me, (thoughts, plan), quarry, (strike.every, strike.windup))
        else {
            return;
        };
        let hits = self.is_there(target)
            && self.is_within(me, target, strike.reach + LUNGE)
            && self.nothing_stops(me, target, loader);
        if hits {
            let from = me.body.position;
            self.land_blow(Blow {
                target,
                by: me.entity,
                from,
                kind: &engine("attack"),
                damage: strike.damage,
                push: strike.knockback,
            });
        }
    }

    /// Whether a move may begin or land now: before that, no ray is worth casting.
    fn is_due(&self, thoughts: &Thoughts, plan: &Plan) -> bool {
        self.tick >= plan.swing.map_or(thoughts.next_blow, |(lands, _)| lands)
    }

    /// Starts a move when it is time; who it is for, once it lands.
    pub(super) fn swings(
        &mut self,
        me: &Me,
        (thoughts, plan): (&mut Thoughts, &mut Plan),
        quarry: Option<Known>,
        pace: (f32, f32),
    ) -> Option<Entity> {
        self.moves(me, (thoughts, plan), quarry, pace, EntityAction::Attack)
    }

    /// A move that begins by showing `first`.
    fn moves(
        &mut self,
        me: &Me,
        (thoughts, plan): (&mut Thoughts, &mut Plan),
        quarry: Option<Known>,
        (every, windup): (f32, f32),
        first: EntityAction,
    ) -> Option<Entity> {
        let now = self.tick;
        if let Some((lands, target)) = plan.swing {
            if now < lands {
                return None;
            }
            plan.swing = None;
            return Some(target);
        }
        let quarry = quarry.filter(|_| now >= thoughts.next_blow)?;
        thoughts.next_blow = now + ticks(every);
        self.mob_acted(me.entity, first);
        if windup > 0.0 {
            plan.swing = Some((now + ticks(windup), quarry.entity));
            return None;
        }
        Some(quarry.entity)
    }

    pub(super) fn shoot_with(
        &mut self,
        me: &Me,
        (thoughts, plan): (&mut Thoughts, &mut Plan),
        quarry: Option<Known>,
        shot: &Shot,
        loader: &ColumnLoader,
    ) {
        if !self.is_due(thoughts, plan) {
            return;
        }
        let away = |known: &Known| me.away_from(known.at);
        let quarry = quarry
            .filter(|known| known.visible && (shot.range.0..=shot.range.1).contains(&away(known)))
            .filter(|known| self.nothing_stops(me, known.entity, loader));
        let pace = (shot.every, shot.windup);
        let first = match shot.windup > 0.0 {
            true => EntityAction::Draw,
            false => EntityAction::Attack,
        };
        let Some(target) = self.moves(me, (thoughts, plan), quarry, pace, first) else {
            return;
        };
        let known = (thoughts.of(target).copied())
            .filter(|known| known.visible && self.nothing_stops(me, target, loader));
        let kind = self.rules.entities.key(&shot.projectile);
        let def = kind.and_then(|kind| self.rules.entity(kind)?.projectile.clone());
        let (Some(known), Some(kind), Some(def)) = (known, kind, def) else {
            return;
        };
        let Some(body) = self.ecs.bodies.get(target).copied() else {
            return;
        };
        let from = me.body.eyes();
        let middle = known.at + DVec3::Y * (body.stature.height * 0.6);
        // On the ground, nobody keeps falling.
        let moves = match body.on_ground {
            true => known.moves.with_y(0.0),
            false => known.moves,
        };
        let mut chance = self.chance(me.entity, 6);
        let moves = moves * f64::from(chance.range(shot.lead));
        let Some(straight) = def.aimed(from, middle, moves, shot.speed) else {
            return;
        };
        let mut off = || f64::from(chance.signed() * shot.spread.to_radians());
        let aside = DVec3::new(off(), off(), off()) * shot.speed;
        if first == EntityAction::Draw {
            self.mob_acted(me.entity, EntityAction::Attack);
        }
        self.launch(Launch {
            kind,
            by: me.entity,
            from,
            velocity: straight + aside,
            damage: shot.damage,
            power: 1.0,
            item: None,
        });
    }

    /// Harm done by someone, with its push, and what the victim makes of it.
    pub(in crate::game) fn land_blow(&mut self, blow: Blow<'_>) -> f32 {
        let damage = self.geared(blow.by, CreatureStat::Damage, blow.damage);
        let damage = damage * self.strength_at_home(blow.by);
        let dealt = self.hurt(blow.target, blow.kind, damage);
        // It reached them, even if another blow had just spent their weakness.
        self.note_landed(blow.by, blow.target);
        if dealt <= 0.0 {
            return dealt;
        }
        self.learn_of(blow.by, Rearing::STRIKES);
        if *blow.kind == engine("attack") {
            let nature = self.nature_of(blow.by).cloned();
            let inflicts = nature.as_ref().map_or(&[][..], |nature| &nature.inflicts);
            self.inflict(blow.target, inflicts, Some(blow.by));
        }
        let rules = &self.rules.survival.rules.combat;
        let resistance = self.mob_resistance(blow.target).unwrap_or(0.0);
        if let Some(body) = self.ecs.bodies.get_mut(blow.target)
            && self.ecs.mounts.get(blow.target).is_none()
        {
            let push = knockback(blow.from, body.position, 1.0, resistance, rules);
            body.velocity += push * f64::from(blow.push) / TICK;
            body.on_ground = false;
        }
        let tick = self.tick;
        if blow.by == self.player
            && let Some(mob) = self.ecs.mobs.get_mut(blow.target)
        {
            mob.struck = Some(tick);
            mob.beheading = 0.0;
        }
        if self.owner_of(blow.by) == Some(self.player)
            && let Some(mob) = self.ecs.mobs.get_mut(blow.target)
        {
            mob.bitten = Some(tick);
        }
        self.offend(blow.target, blow.by);
        if !self.devour(blow.target, blow.by) {
            self.settle_mob(blow.target);
        }
        dealt
    }
}

/// A blow about to land; `push`: share of that of a player's full blow, away from `from`.
pub(in crate::game) struct Blow<'a> {
    pub target: Entity,
    pub by: Entity,
    pub from: DVec3,
    pub kind: &'a strata_core::id::Identifier,
    pub damage: f32,
    pub push: f32,
}

#[cfg(test)]
#[allow(clippy::unwrap_used)]
#[path = "archer_tests.rs"]
mod tests;
