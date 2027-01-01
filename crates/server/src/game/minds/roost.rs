//! Flyers that sleep hanging from a ceiling. The place is looked for a few columns at a
//! time; none found, they do something else.

use super::{Game, Me, ticks};
use crate::ecs::{Aim, MoveIntent, Plan, Thoughts, Travel};
use crate::loader::ColumnLoader;
use glam::{DVec2, DVec3};
use strata_core::mind::{Mind, Roost};
use strata_core::path::Grid;
use strata_core::physics::{Body, Terrain};
use strata_protocol::Posture;

/// Columns looked at in a thought, and how high above it.
const COLUMNS: usize = 6;
const HIGH: i32 = 12;
/// Seconds to get there.
const PATIENCE: f32 = 15.0;
/// So near, it goes straight to its place, and there holds on.
const CLOSE: f64 = 1.2;
const HOLDS: f64 = 0.08;

impl Game {
    pub(super) fn may_roost(
        &self,
        me: &Me,
        mind: &Mind,
        thoughts: &Thoughts,
        roost: &Roost,
    ) -> bool {
        me.peril.is_none()
            && !self.is_wronged(mind, thoughts)
            && (self.nearest(me, mind, thoughts, &roost.wary))
                .is_none_or(|known| me.away_from(known.at) > roost.within)
    }

    /// Whether it is over.
    pub(super) fn roost(
        &mut self,
        me: &Me,
        thoughts: &mut Thoughts,
        plan: &mut Plan,
        roost: &Roost,
        loader: &ColumnLoader,
    ) -> bool {
        let Some(place) = plan.place else {
            plan.place = self.ceiling_near(me, roost.range, loader);
            plan.until = Some(self.tick + ticks(PATIENCE));
            return plan.place.is_none();
        };
        let left = place - me.body.position;
        if left.length() > CLOSE {
            thoughts.asleep = None;
            self.lie(me.entity, None);
            let aim = Aim::Place {
                at: place,
                within: CLOSE / 2.0,
            };
            self.mob_go(me.entity, aim, false);
            let lost = matches!(
                self.mob_travel(me.entity),
                Travel::Blocked | Travel::Partial
            );
            return lost || plan.until.is_some_and(|until| self.tick >= until);
        }
        self.mob_stop(me.entity);
        if !self.is_ceiling(me, place, loader) {
            return true;
        }
        if left.y > HOLDS || left.with_y(0.0).length() > HOLDS * 3.0 {
            self.steer(
                me.entity,
                MoveIntent {
                    heading: DVec2::new(left.x, left.z).clamp_length_max(1.0) * 0.6,
                    rise: 0.4,
                    ..MoveIntent::default()
                },
            );
            return plan.until.is_some_and(|until| self.tick >= until);
        }
        self.steer(me.entity, MoveIntent::default());
        self.lie(me.entity, Some(Posture::Hanging));
        self.look_at(me.entity, None);
        thoughts.asleep = Some(roost.senses);
        plan.until = None;
        false
    }

    /// Feet of one hanging from the first ceiling found above or around.
    fn ceiling_near(&self, me: &Me, range: f64, loader: &ColumnLoader) -> Option<DVec3> {
        let mut chance = self.chance(me.entity, 9);
        (0..COLUMNS).find_map(|turn| {
            let share = if turn == 0 { 0.0 } else { range };
            let mut aside = || f64::from(chance.signed()) * share;
            let from = me.body.position + DVec3::new(aside(), 0.0, aside());
            self.ceiling_over(me, from, loader)
        })
    }

    fn ceiling_over(&self, me: &Me, from: DVec3, loader: &ColumnLoader) -> Option<DVec3> {
        let terrain = self.terrain(loader);
        let cell = from.floor().as_ivec3();
        let is_open = |up: i32| {
            let block = terrain.block(cell.x, cell.y + up, cell.z);
            block.shape.is_empty() && block.liquid == 0 && !block.harm
        };
        let up = (0..HIGH).take_while(|&up| is_open(up)).count() as i32;
        let roof = f64::from(cell.y + up);
        let at = DVec3::new(
            f64::from(cell.x) + 0.5,
            roof - me.body.stature.height,
            f64::from(cell.z) + 0.5,
        );
        // High enough above a floor to be out of the way.
        let lofty = up >= 2 || is_open(-1);
        (up > 0 && lofty && self.is_ceiling(me, at, loader) && !self.is_occupied(me, at))
            .then_some(at)
    }

    /// Whether someone else is there, whom it would push in vain, or on the way there.
    fn is_occupied(&self, me: &Me, place: DVec3) -> bool {
        let mut body = me.body;
        body.position = place;
        (self.ecs.mobs.iter())
            .filter(|&(entity, _)| entity != me.entity)
            .filter_map(|(entity, _)| self.mob_box(entity))
            .any(|other| other.overlaps(&body.aabb()))
            || self.is_awaited(me, &body)
    }

    /// Whether another is on its way there.
    fn is_awaited(&self, me: &Me, body: &Body) -> bool {
        (self.ecs.thoughts.iter())
            .filter(|&(entity, _)| entity != me.entity)
            .filter_map(|(entity, thoughts)| {
                let place = thoughts.moves.as_ref()?.plan.place?;
                let stature = self.ecs.bodies.get(entity)?.stature;
                Some(Body::of(stature, place).aabb())
            })
            .any(|other| other.overlaps(&body.aabb()))
    }

    /// Something whole to hold on to right above, and room to hang there.
    fn is_ceiling(&self, me: &Me, place: DVec3, loader: &ColumnLoader) -> bool {
        let terrain = self.terrain(loader);
        let above = (place + DVec3::Y * (me.body.stature.height + 0.5))
            .floor()
            .as_ivec3();
        let there = Body {
            position: place - DVec3::Y * 0.01,
            ..me.body
        };
        terrain.block(above.x, above.y, above.z).shape.is_full()
            && !(there.aabb()).collides(&|x, y, z| terrain.shape(x, y, z))
    }
}
