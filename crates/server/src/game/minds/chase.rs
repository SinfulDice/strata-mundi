//! Going after someone, by sight, by ear, then from memory.

use super::{Game, Me, ticks};
use crate::ecs::{Aim, Known, Plan, Travel};
use glam::DVec3;
use strata_core::mind::Seconds;
use strata_protocol::EntityAction;

/// Seconds between two places looked at around where it lost them, and how far those are.
const LOOKS_EVERY: Seconds = (1.0, 2.0);
const AROUND: f64 = 5.0;
/// How far aside it looks meanwhile, in radians.
const ASIDE: f32 = 1.4;
/// A noise this far from the last one is worth a sign, in blocks.
const ELSEWHERE: f64 = 4.0;
/// Seconds a flyer goes one way before it turns, above who it keeps away from.
const TURNS: Seconds = (0.8, 1.8);

impl Game {
    /// Whether it gives up.
    pub(super) fn hunt(
        &mut self,
        me: &Me,
        plan: &mut Plan,
        quarry: Option<Known>,
        (near, run, search): (f64, bool, f32),
    ) -> bool {
        let Some(quarry) = quarry else {
            return true;
        };
        plan.whom = Some(quarry.entity);
        if quarry.visible {
            (plan.until, plan.place) = (None, None);
            let aim = Aim::Entity {
                entity: quarry.entity,
                within: near,
            };
            self.mob_go(me.entity, aim, run);
            let look = self.towards(me, &quarry);
            self.look_at(me.entity, look);
            return false;
        }
        if plan.place != Some(quarry.at) {
            let elsewhere = |before: DVec3| before.distance(quarry.at) > ELSEWHERE;
            if self.is_news(me, &quarry) && plan.place.is_none_or(elsewhere) {
                self.mob_acted(me.entity, EntityAction::Hear);
            }
            // Seen or heard since.
            (plan.place, plan.until) = (Some(quarry.at), None);
            self.look_at(me.entity, None);
            let (at, within) = (quarry.at, 1.0);
            self.mob_go(me.entity, Aim::Place { at, within }, run);
            return false;
        }
        let Some(until) = plan.until else {
            let aim = Aim::Place {
                at: quarry.at,
                within: 1.0,
            };
            self.mob_go(me.entity, aim, run);
            let travel = self.mob_travel(me.entity);
            let on_its_way = matches!(travel, Travel::Searching | Travel::Going);
            if !on_its_way {
                plan.until = Some(self.tick + ticks(search));
            }
            return false;
        };
        if self.tick >= plan.next {
            let mut chance = self.chance(me.entity, 5);
            plan.next = self.tick + ticks(chance.range(LOOKS_EVERY));
            let offset = DVec3::new(chance.signed().into(), 0.0, chance.signed().into());
            let aim = Aim::Place {
                at: quarry.at + offset * AROUND,
                within: 1.0,
            };
            self.mob_go(me.entity, aim, false);
            let yaw = (self.ecs.mobs.get(me.entity)).map_or(0.0, |mob| mob.yaw);
            self.look_at(me.entity, Some([yaw + chance.signed() * ASIDE, 0.0]));
        }
        self.tick >= until
    }

    /// A noise it has not gone after yet, whatever it did since.
    fn is_news(&mut self, me: &Me, quarry: &Known) -> bool {
        let Some(mob) = self.ecs.mobs.get_mut(me.entity).filter(|_| quarry.by_ear) else {
            return false;
        };
        let news = mob.followed.is_none_or(|tick| quarry.perceived > tick);
        mob.followed = Some(quarry.perceived);
        news
    }

    pub(super) fn keep_away(
        &mut self,
        me: &Me,
        plan: &mut Plan,
        quarry: Option<Known>,
        (least, most, run): (f64, f64, bool),
    ) -> bool {
        let Some(quarry) = quarry else {
            return true;
        };
        plan.whom = Some(quarry.entity);
        let (away, enough) = (me.away_from(quarry.at), (least + most) / 2.0);
        // Once it steps back, it goes on until it has some room.
        let limit = if plan.place.is_some() { enough } else { least };
        plan.place = (away < limit).then_some(quarry.at);
        match plan.place {
            Some(from) => {
                let distance = enough;
                self.mob_go(me.entity, Aim::Away { from, distance }, run);
            }
            None if me.body.flying => self.circle(me, plan, &quarry, (enough, run)),
            None => self.mob_stop(me.entity),
        }
        let look = self.towards(me, &quarry);
        self.look_at(me.entity, look);
        false
    }

    /// A flyer does not wait in one place: it goes from side to side above its quarry, and
    /// so finds from where to reach them.
    fn circle(&mut self, me: &Me, plan: &mut Plan, quarry: &Known, (far, run): (f64, bool)) {
        if self.tick < plan.next {
            return;
        }
        plan.next = self.tick + ticks(self.chance(me.entity, 23).range(TURNS));
        let offset = me.body.position - quarry.at;
        let turn = self.chance(me.entity, 24).signed() * std::f32::consts::FRAC_PI_2;
        let angle = offset.z.atan2(offset.x) + f64::from(turn);
        let flat = far * f64::from(self.chance(me.entity, 25).range((0.5, 0.9)));
        let up = f64::from(self.chance(me.entity, 26).range((1.5, 3.5)));
        let at = quarry.at + DVec3::new(angle.cos() * flat, up, angle.sin() * flat);
        self.mob_go(me.entity, Aim::Place { at, within: 0.8 }, run);
    }
}
