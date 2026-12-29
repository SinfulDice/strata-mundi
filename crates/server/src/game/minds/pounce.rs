//! Leaping on someone: it gathers itself, leaps where they are, and strikes if it touches
//! them before it lands.

use super::fight::Blow;
use super::{Game, Me, ticks};
use crate::ecs::{Entity, Known, Plan, Thoughts};
use crate::loader::ColumnLoader;
use glam::DVec3;
use strata_core::mind::Pounce;
use strata_core::physics::TICK;
use strata_core::survival::engine;

/// Between the two bodies, when it touches.
const CLAWS: f64 = 0.4;
/// Seconds after which a leap is over, wherever it is, and ticks before it may have landed.
const LONGEST: f32 = 1.5;
const LEAVES: u64 = 3;
/// How much higher or lower than itself it leaps, in blocks.
const RISE: f64 = 1.5;

impl Game {
    pub(super) fn may_pounce(&self, me: &Me, known: &Known, pounce: &Pounce) -> bool {
        let away = me.way_from(known.at);
        known.visible
            && (pounce.range.0..=pounce.range.1).contains(&away)
            && (known.at.y - me.body.position.y).abs() <= RISE
    }

    /// Whether it is over.
    pub(super) fn pounce(
        &mut self,
        me: &Me,
        (thoughts, plan): (&mut Thoughts, &mut Plan),
        quarry: Option<Known>,
        pounce: &Pounce,
        loader: &ColumnLoader,
    ) -> bool {
        if let Some(until) = plan.until {
            let touched = plan.whom.filter(|&target| {
                self.is_there(target)
                    && self.is_within(me, target, CLAWS)
                    && self.nothing_stops(me, target, loader)
            });
            if let Some(target) = touched {
                self.land_blow(Blow {
                    target,
                    by: me.entity,
                    from: me.body.position,
                    kind: &engine("attack"),
                    damage: pounce.damage,
                    push: pounce.knockback,
                });
                return true;
            }
            return self.tick >= until || self.tick >= plan.next && me.body.on_ground;
        }
        let quarry = quarry.filter(|known| {
            me.body.on_ground
                && self.may_pounce(me, known, pounce)
                && self.nothing_stops(me, known.entity, loader)
        });
        let pace = (pounce.every, pounce.windup);
        let Some(target) = self.swings(me, (thoughts, plan), quarry, pace) else {
            return false;
        };
        if !self.leap(me, target, pounce.speed) {
            return true;
        }
        (plan.whom, plan.next) = (Some(target), self.tick + LEAVES);
        plan.until = Some(self.tick + ticks(LONGEST));
        false
    }

    /// Off the ground, to come down where the target now is.
    fn leap(&mut self, me: &Me, target: Entity, speed: f64) -> bool {
        let gravity = self.mob_def(me.entity).map(|def| def.gait().gravity);
        let at = self.ecs.bodies.get(target).map(|body| body.position);
        let (Some(gravity), Some(at)) = (gravity, at) else {
            return false;
        };
        let way = at - me.body.position;
        let flight = (way.with_y(0.0).length() / speed).max(TICK * 4.0);
        let rises = (way.y / flight + gravity * flight / 2.0).max(0.0);
        if let Some(body) = self.ecs.bodies.get_mut(me.entity) {
            body.velocity = way.with_y(0.0) / flight + DVec3::Y * rises;
            body.on_ground = false;
        }
        true
    }
}
