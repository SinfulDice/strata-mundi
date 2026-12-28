//! What a creature does among its kin: staying together, not on top of each other, and
//! hunting as one. Kin feel where each other are, without looking: a few of the nearest,
//! counted anew now and then.

use super::perceive::within;
use super::{Game, Me, Rays, ticks};
use crate::ecs::{Aim, Entity, Known, Plan, Thoughts, Travel};
use glam::DVec3;
use std::f64::consts::{PI, TAU};
use strata_core::mind::{Mind, Surround};

/// How far kin feel each other, in blocks, how many of them, and ticks between two counts.
const REACH: f64 = 24.0;
const COMPANY: usize = 7;
const COUNTED_EVERY: u64 = 20;
/// Room taken beyond the distance asked for, so that two do not step aside for ever.
const ROOM: f64 = 1.0;
/// Its kin out of reach, it lets them be this long, in ticks, unless they come this near
/// or go this far, in blocks.
const CUT_OFF: u64 = 1200;
const MOVED: f64 = 4.0;
/// Its side of the quarry out of reach, it hunts straight on this long, in ticks.
const HEMMED_IN: u64 = 100;
/// Ticks between two calls to its kin.
const CALLS_EVERY: u64 = 10;
/// Farther than this from its side of the quarry, in radians, it goes around; it closes in
/// once near it.
const ASIDE: f64 = 1.0;
const BESIDE: f64 = 0.4;
/// The most it goes around at once: straight on would lead through the quarry.
const ARC: f64 = 0.9;

fn wrapped(angle: f64) -> f64 {
    (angle + PI).rem_euclid(TAU) - PI
}

/// The angle around the quarry for the first of `angles`, all spread evenly while moving
/// as little as they can: each keeps its rank around it.
pub(super) fn side(angles: &[f64]) -> f64 {
    let step = TAU / angles.len().max(1) as f64;
    let mut order: Vec<usize> = (0..angles.len()).collect();
    order.sort_by(|&a, &b| angles[a].total_cmp(&angles[b]).then(a.cmp(&b)));
    let turned = |(rank, &index): (usize, &usize)| angles[index] - rank as f64 * step;
    let start = order.iter().enumerate().map(turned).sum::<f64>() / angles.len().max(1) as f64;
    let rank = order.iter().position(|&index| index == 0).unwrap_or(0);
    wrapped(start + rank as f64 * step)
}

impl Game {
    /// Counts its nearest kin anew when it is time.
    pub(super) fn count_kin(&self, me: &Me, mind: &Mind, thoughts: &mut Thoughts, rays: &mut Rays) {
        if self.tick < thoughts.count_next || !mind.is_social() {
            return;
        }
        // Each in its own tick.
        let turn = (self.tick + me.entity.index() as u64) % COUNTED_EVERY;
        thoughts.count_next = self.tick + COUNTED_EVERY - turn;
        let feet = me.body.position;
        let mut near: Vec<(f64, Entity)> = within(rays.grid(self), (feet - REACH, feet + REACH))
            .filter(|&entity| entity != me.entity && self.bonds(mind, me.entity, entity).kin)
            .filter_map(|entity| Some((self.place_of(entity)?.distance(feet), entity)))
            .filter(|(away, _)| *away <= REACH)
            .collect();
        near.sort_by(|a, b| a.0.total_cmp(&b.0).then(a.1.cmp(&b.1)));
        thoughts.kin = near.into_iter().take(COMPANY).map(|(_, kin)| kin).collect();
    }

    fn place_of(&self, entity: Entity) -> Option<DVec3> {
        self.ecs.bodies.get(entity).map(|body| body.position)
    }

    /// The middle of its kin, without itself.
    pub(super) fn middle_of_kin(&self, thoughts: &Thoughts) -> Option<DVec3> {
        let places = thoughts.kin.iter().filter_map(|&kin| self.place_of(kin));
        let (sum, count) = places.fold((DVec3::ZERO, 0), |(sum, n), at| (sum + at, n + 1));
        (count > 0).then(|| sum / f64::from(count))
    }

    pub(super) fn gather(
        &mut self,
        me: &Me,
        thoughts: &mut Thoughts,
        (near, run): (f64, bool),
    ) -> bool {
        let Some(at) = self.middle_of_kin(thoughts) else {
            return true;
        };
        // From now on it strolls around where they are.
        thoughts.home = None;
        self.mob_go(me.entity, Aim::Place { at, within: near }, run);
        let travel = self.mob_travel(me.entity);
        if matches!(travel, Travel::Partial | Travel::Blocked) {
            thoughts.cut_off = Some((at, self.tick + CUT_OFF));
        }
        !matches!(travel, Travel::Searching | Travel::Going)
    }

    /// Whether it lately found no way to its kin, who are still there.
    pub(super) fn is_cut_off(&self, thoughts: &Thoughts, middle: DVec3) -> bool {
        (thoughts.cut_off)
            .is_some_and(|(at, until)| self.tick < until && at.distance(middle) < MOVED)
    }

    /// The nearest of its kin closer than `apart`.
    pub(super) fn too_close(&self, me: &Me, thoughts: &Thoughts, apart: f64) -> Option<DVec3> {
        (thoughts.kin.iter().filter_map(|&kin| self.place_of(kin)))
            .map(|at| (me.away_from(at), at))
            .filter(|(away, _)| *away < apart)
            .min_by(|a, b| a.0.total_cmp(&b.0))
            .map(|(_, at)| at)
    }

    /// One side step, away from where that one was: the two do not turn around each other.
    pub(super) fn step_aside(
        &mut self,
        me: &Me,
        thoughts: &Thoughts,
        plan: &mut Plan,
        apart: f64,
    ) -> bool {
        let Some(from) = plan.place else {
            plan.place = self.too_close(me, thoughts, apart);
            if let Some(from) = plan.place {
                let distance = apart + ROOM;
                self.mob_go(me.entity, Aim::Away { from, distance }, false);
            }
            return plan.place.is_none();
        };
        let going = matches!(
            self.mob_travel(me.entity),
            Travel::Searching | Travel::Going
        );
        !going || me.away_from(from) >= apart + ROOM
    }

    /// Hunting among its kin: each comes from its own side.
    pub(super) fn surround(
        &mut self,
        me: &Me,
        thoughts: &Thoughts,
        (plan, quarry): (&mut Plan, Option<Known>),
        hunt: &Surround,
    ) -> bool {
        let alone = (hunt.near, hunt.run, hunt.search);
        let Some(seen) = quarry.filter(|quarry| quarry.visible) else {
            return self.hunt(me, plan, quarry, alone);
        };
        if self.tick >= plan.next {
            plan.next = self.tick + CALLS_EVERY;
            self.call_kin(me, thoughts, seen, hunt.call);
        }
        let angle = |at: DVec3| (at.z - seen.at.z).atan2(at.x - seen.at.x);
        let mut angles = vec![angle(me.body.position)];
        let hunts = |kin: Entity| {
            let moves = self.ecs.thoughts.get(kin)?.moves.as_ref()?;
            (moves.plan.whom == Some(seen.entity)).then_some(())
        };
        let others = thoughts.kin.iter().filter(|&&kin| hunts(kin).is_some());
        angles.extend(others.filter_map(|&kin| Some(angle(self.place_of(kin)?))));
        let aside = wrapped(side(&angles) - angles[0]);
        let limit = if plan.place.is_some() { BESIDE } else { ASIDE };
        let travel = self.mob_travel(me.entity);
        if plan.place.is_some() && matches!(travel, Travel::Partial | Travel::Blocked) {
            plan.straight_until = self.tick + HEMMED_IN;
        }
        let straight = self.tick < plan.straight_until;
        if angles.len() < 2 || aside.abs() < limit || straight {
            plan.place = None;
            let next = plan.next;
            let over = self.hunt(me, plan, quarry, alone);
            plan.next = next;
            return over;
        }
        plan.whom = Some(seen.entity);
        let towards = angles[0] + aside.clamp(-ARC, ARC);
        let at = seen.at + DVec3::new(towards.cos(), 0.0, towards.sin()) * hunt.radius;
        plan.place = Some(at);
        self.mob_go(me.entity, Aim::Place { at, within: 0.5 }, hunt.run);
        let look = self.towards(me, &seen);
        self.look_at(me.entity, look);
        false
    }

    /// Its kin nearby know where the quarry is, unless they see it themselves.
    pub(super) fn call_kin(&mut self, me: &Me, thoughts: &Thoughts, quarry: Known, call: f64) {
        for &kin in &thoughts.kin {
            if (self.place_of(kin)).is_none_or(|at| me.away_from(at) > call) {
                continue;
            }
            let Some(theirs) = self.ecs.thoughts.get_mut(kin) else {
                continue;
            };
            let told = Known {
                visible: false,
                looked: 0,
                ..quarry
            };
            match (theirs.known.iter_mut()).find(|known| known.entity == quarry.entity) {
                Some(known) if known.visible => {}
                Some(known) => {
                    *known = Known {
                        looked: known.looked,
                        ..told
                    }
                }
                None => theirs.known.push(told),
            }
        }
    }

    /// Whether it still resents a blow.
    pub(super) fn is_wronged(&self, mind: &Mind, thoughts: &Thoughts) -> bool {
        (thoughts.offence)
            .is_some_and(|offence| self.tick.saturating_sub(offence.tick) <= ticks(mind.grudge))
    }
}
