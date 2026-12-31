//! The dive of a flyer: a screech, then straight to where its quarry is at that moment.

use super::fight::Blow;
use super::{Game, Me, ticks};
use crate::ecs::{Known, MoveIntent, Plan};
use crate::loader::ColumnLoader;
use glam::{DVec2, DVec3};
use strata_core::mind::Swoop;
use strata_core::raycast::is_barred;
use strata_core::survival::engine;
use strata_protocol::EntityAction;

/// Between the two bodies, when it touches.
const CLAWS: f64 = 0.35;
/// Blocks it goes on for past the place it aimed at.
const PAST: f64 = 1.5;
/// Under this share of its speed, it has met something.
const STOPPED: f64 = 0.3;
const LEAVES: u64 = 4;

impl Game {
    pub(super) fn may_swoop(
        &self,
        me: &Me,
        known: &Known,
        swoop: &Swoop,
        loader: &ColumnLoader,
    ) -> bool {
        let away = me.away_from(known.at);
        me.body.flying
            && known.visible
            && (swoop.range.0..=swoop.range.1).contains(&away)
            && self.is_open(me, known, loader)
    }

    /// Whether it is over.
    pub(super) fn swoop(
        &mut self,
        me: &Me,
        plan: &mut Plan,
        quarry: Option<Known>,
        swoop: &Swoop,
        loader: &ColumnLoader,
    ) -> bool {
        if plan.until.is_some() {
            return self.dive(me, plan, swoop, loader);
        }
        let quarry = quarry.filter(|known| known.visible && self.is_open(me, known, loader));
        let Some(quarry) = quarry else {
            return true;
        };
        let look = self.towards(me, &quarry);
        self.look_at(me.entity, look);
        if plan.whom.is_none() {
            self.mob_stop(me.entity);
            self.mob_acted(me.entity, EntityAction::Draw);
            (plan.whom, plan.next) = (Some(quarry.entity), self.tick + ticks(swoop.windup));
        }
        if self.tick >= plan.next {
            self.start_dive(me, plan, &quarry);
        }
        false
    }

    /// Its whole body fits on the way to the middle of theirs.
    fn is_open(&self, me: &Me, known: &Known, loader: &ColumnLoader) -> bool {
        let Some(middle) = self.heart_of(known) else {
            return false;
        };
        let terrain = self.terrain(loader);
        let (space, start) = (me.body.aabb(), me.body.position);
        let aside = (space.max - space.min) / 2.0;
        let centre = start + DVec3::Y * aside.y;
        [-1.0, 1.0].into_iter().all(|side| {
            let corner = aside * side * 0.9;
            !is_barred(&terrain, centre + corner, middle + corner)
        })
    }

    fn heart_of(&self, known: &Known) -> Option<DVec3> {
        let body = self.ecs.bodies.get(known.entity)?;
        Some(body.position + DVec3::Y * (body.stature.height * 0.6))
    }

    fn start_dive(&mut self, me: &Me, plan: &mut Plan, quarry: &Known) {
        let speed = (self.mob_def(me.entity)).map_or(1.0, |def| def.gait().fly_fast.max(1.0));
        let centre = me.body.position + DVec3::Y * (me.body.stature.height / 2.0);
        let way = self.heart_of(quarry).unwrap_or(centre) - centre;
        let course = way.normalize_or_zero();
        let seconds = (way.length() + PAST) / speed;
        plan.place = Some(course);
        plan.until = Some(self.tick + ticks(seconds as f32).max(LEAVES));
        plan.next = self.tick + LEAVES;
        self.mob_acted(me.entity, EntityAction::Attack);
        if let Some(body) = self.ecs.bodies.get_mut(me.entity) {
            body.velocity = course * speed;
        }
        self.go_straight(me, course);
    }

    fn go_straight(&mut self, me: &Me, course: DVec3) {
        let moves = MoveIntent {
            heading: DVec2::new(course.x, course.z),
            rise: course.y as f32,
            run: true,
            ..MoveIntent::default()
        };
        self.steer(me.entity, moves);
    }

    fn dive(&mut self, me: &Me, plan: &mut Plan, swoop: &Swoop, loader: &ColumnLoader) -> bool {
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
                damage: swoop.damage,
                push: swoop.knockback,
            });
            return true;
        }
        let speed = (self.mob_def(me.entity)).map_or(0.0, |def| def.gait().fly_fast);
        let stopped = self.tick >= plan.next && me.body.velocity.length() < speed * STOPPED;
        if let Some(course) = plan.place {
            self.go_straight(me, course);
        }
        stopped || me.body.on_ground || plan.until.is_some_and(|until| self.tick >= until)
    }
}
