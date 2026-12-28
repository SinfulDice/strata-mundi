//! Going to food lying around, and to a mate.

use super::{Game, Me, within};
use crate::ecs::{Aim, Entity, Plan, Travel};
use crate::game::mobs::Meal;
use glam::DVec3;
use strata_core::content::ItemId;
use strata_core::mind::look_angles;

/// From here it eats, in blocks beyond its own half-width.
const BITE: f64 = 0.8;
/// So near its mate it stops: the birth needs no more.
const BESIDE: f64 = 0.4;
/// Food it could not get to is left alone so long, in ticks.
const SPURNED: u64 = 200;

impl Game {
    /// The nearest food it could use.
    pub(super) fn food_for(&self, me: &Me, range: f64) -> Option<(Entity, ItemId, DVec3)> {
        if !self.rearing(me.entity)?.hungry {
            return None;
        }
        let eats = &self.livestock_of(me.entity)?.eats;
        let feet = me.body.position;
        within(&self.pasture.food, (feet - range, feet + range))
            .filter_map(|food| {
                let drop = self.ecs.drops.get(food)?;
                let (item, at) = (drop.stack.item, drop.body.position);
                let away = me.away_from(at);
                (away <= range && eats.contains(&item)).then_some((away, (food, item, at)))
            })
            .min_by(|a, b| a.0.total_cmp(&b.0).then(a.1.0.cmp(&b.1.0)))
            .map(|(_, food)| food)
    }

    /// Whether it is over.
    pub(super) fn forage(&mut self, me: &Me, plan: &mut Plan, range: f64) -> bool {
        let Some((food, item, at)) = self.food_for(me, range) else {
            return true;
        };
        self.look_at(me.entity, Some(look_angles(at - me.body.eyes())));
        let reach = me.body.stature.width / 2.0 + BITE;
        if me.away_from(at) <= reach {
            if self.feed(me.entity, item, false) == Meal::Eaten {
                self.take_food(food, item);
            }
            return true;
        }
        let within = reach * 0.8;
        self.mob_go(me.entity, Aim::Place { at, within }, false);
        let stuck = matches!(
            self.mob_travel(me.entity),
            Travel::Partial | Travel::Blocked
        );
        let until = *plan.until.get_or_insert(self.tick + SPURNED);
        stuck || self.tick >= until
    }

    pub(super) fn go_to_mate(&mut self, me: &Me) -> bool {
        let Some(mate) = self.rearing(me.entity).and_then(|rearing| rearing.mate) else {
            return true;
        };
        let aim = Aim::Entity {
            entity: mate,
            within: me.body.stature.width + BESIDE,
        };
        self.mob_go(me.entity, aim, false);
        if let Some(known) = self.known_now(mate) {
            let look = self.towards(me, &known);
            self.look_at(me.entity, look);
        }
        false
    }
}
