//! What a creature does when nothing presses it: resting, strolling, following someone.

use super::{Game, Me, ticks};
use crate::ecs::{Aim, Known, Plan, Travel};
use crate::game::terrain::WorldTerrain;
use crate::loader::ColumnLoader;
use glam::DVec3;
use strata_core::content::Movement;
use strata_core::mind::{Seconds, look_angles};
use strata_core::path::Grid;

/// Seconds it looks the same way.
const GAZE: Seconds = (1.5, 4.5);
/// How far aside and up or down it glances, in radians.
const ASIDE: f32 = 1.1;
const TILT: f32 = 0.25;
/// Places tried for a stroll, and how much higher or lower they may be.
const TRIES: usize = 6;
const LEVELS: i32 = 4;
/// A stroll that takes longer is given up.
const LONGEST: f32 = 20.0;

/// How far it strolls, around where, and whether it runs.
type Stroll = (f64, (DVec3, f64), bool);

impl Game {
    pub(super) fn rest(
        &mut self,
        me: &Me,
        plan: &mut Plan,
        lasts: Seconds,
        watched: Option<Known>,
    ) -> bool {
        let now = self.tick;
        let until = *(plan.until).get_or_insert_with(|| now + self.draw(me.entity, 2, lasts));
        if now >= plan.next {
            let mut chance = self.chance(me.entity, 3);
            plan.next = now + ticks(chance.range(GAZE));
            let interested = watched.is_some() && chance.unit() < 0.7;
            plan.whom = watched.filter(|_| interested).map(|known| known.entity);
            let yaw = (self.ecs.mobs.get(me.entity)).map_or(0.0, |mob| mob.yaw);
            plan.look = Some([yaw + chance.signed() * ASIDE, chance.signed() * TILT]);
        }
        let watched = watched.filter(|known| plan.whom == Some(known.entity));
        let look = watched.and_then(|known| self.towards(me, &known));
        self.look_at(me.entity, look.or(plan.look));
        now >= until
    }

    /// Where to look to face someone.
    pub(super) fn towards(&self, me: &Me, known: &Known) -> Option<[f32; 2]> {
        let height = self.ecs.bodies.get(known.entity)?.stature.eyes;
        Some(look_angles(known.at + DVec3::Y * height - me.body.eyes()))
    }

    pub(super) fn wander(
        &mut self,
        me: &Me,
        plan: &mut Plan,
        (range, home, run): Stroll,
        (hides, loader): (bool, &ColumnLoader),
    ) -> bool {
        let Some(at) = plan.place else {
            plan.place = self.stroll(me, range, home, (hides, loader));
            plan.until = Some(self.tick + ticks(LONGEST));
            if let Some(at) = plan.place {
                self.mob_go(me.entity, Aim::Place { at, within: 1.0 }, run);
            }
            return plan.place.is_none();
        };
        self.mob_go(me.entity, Aim::Place { at, within: 1.0 }, run);
        let on_its_way = matches!(
            self.mob_travel(me.entity),
            Travel::Searching | Travel::Going
        );
        !on_its_way || plan.until.is_some_and(|until| self.tick >= until)
    }

    /// A place to go to, at most `range` away, nearer its home when it is far from it, under
    /// cover if it hides.
    pub(super) fn stroll(
        &self,
        me: &Me,
        range: f64,
        (home, around): (DVec3, f64),
        (hides, loader): (bool, &ColumnLoader),
    ) -> Option<DVec3> {
        let mut chance = self.chance(me.entity, 4);
        let feet = me.body.position;
        (0..TRIES).find_map(|_| {
            let mut unit = || f64::from(chance.signed());
            let offset = DVec3::new(unit(), unit(), unit()) * range;
            let mut at = feet + offset.with_y(0.0);
            if at.distance(home) > around {
                at = feet + (home - feet).with_y(0.0).clamp_length_max(range) * unit().abs();
            }
            self.place_near(me, at + DVec3::Y * offset.y.clamp(-3.0, 3.0), loader)
                .filter(|&at| !hides || self.is_covered(at, loader))
        })
    }

    /// The nearest place above or below `at` where such a creature may be at ease.
    pub(super) fn place_near(&self, me: &Me, at: DVec3, loader: &ColumnLoader) -> Option<DVec3> {
        let movement = self.mob_def(me.entity)?.movement;
        let at = match movement {
            Movement::Land => at.with_y(me.body.position.y),
            _ => at,
        };
        self.standing_place(movement, me.body.stature.height, at, loader)
    }

    /// The nearest place above or below `at` for a body of this height, however wide.
    pub(in crate::game) fn standing_place(
        &self,
        movement: Movement,
        height: f64,
        at: DVec3,
        loader: &ColumnLoader,
    ) -> Option<DVec3> {
        let terrain = WorldTerrain::new(loader, &self.rules, self.border);
        let (x, z) = (at.x.floor() as i32, at.z.floor() as i32);
        let floor = at.y.floor() as i32;
        let head = (height.ceil() as i32).max(1);
        let free = |y: i32| {
            let block = terrain.block(x, y, z);
            block.shape.is_empty() && !block.harm
        };
        let wet = |y: i32| terrain.block(x, y, z).liquid > 0;
        (0..=LEVELS * 2)
            .map(|step| {
                floor
                    + if step % 2 == 0 {
                        step / 2
                    } else {
                        -step / 2 - 1
                    }
            })
            .find(|&y| {
                let room = (y..y + head).all(free);
                room && match movement {
                    Movement::Land => {
                        let ground = terrain.block(x, y - 1, z);
                        !wet(y) && !ground.shape.is_empty() && !ground.shape.overflows()
                    }
                    Movement::Water => (y..y + head).all(wet),
                    Movement::Air => !(y..y + head).any(wet),
                }
            })
            .map(|y| DVec3::new(f64::from(x) + 0.5, f64::from(y), f64::from(z) + 0.5))
    }

    pub(super) fn follow(
        &mut self,
        me: &Me,
        known: Option<Known>,
        (near, run): (f64, bool),
    ) -> bool {
        let Some(known) = known else {
            return true;
        };
        let aim = Aim::Entity {
            entity: known.entity,
            within: near,
        };
        self.mob_go(me.entity, aim, run);
        let look = self.towards(me, &known);
        self.look_at(me.entity, look);
        self.mob_travel(me.entity) == Travel::Arrived
    }
}
