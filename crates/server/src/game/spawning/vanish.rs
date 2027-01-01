//! Creatures left behind go away, if their category says so and nobody cares about them.

use super::Game;
use crate::clock::TICKS_PER_SECOND;
use crate::ecs::{Entity, Mob};
use crate::loader::ColumnLoader;
use strata_core::coords::BlockPos;
use strata_core::light::glimpse;
use strata_core::spawning::Vanishing;

impl Game {
    /// How it goes away once left behind, if it ever does.
    pub(in crate::game) fn vanishing(&self, mob: &Mob) -> Option<Vanishing> {
        let spawning = &self.rules.spawning;
        let category = spawning.category(spawning.category_of(mob.kind)?)?;
        category.vanishes.filter(|_| !mob.is_kept())
    }

    /// Whether no rule would make it appear where it is, for the light, the hour or, out of its cave, the
    /// place. Near the
    /// player it stays: they are at grips.
    fn is_misplaced(&self, entity: Entity, away: f64, loader: &ColumnLoader) -> bool {
        let (Some(mob), Some(body)) = (self.ecs.mobs.get(entity), self.ecs.bodies.get(entity))
        else {
            return false;
        };
        let feet = body.position.floor().as_ivec3();
        let cell = BlockPos::new(feet.x, feet.y, feet.z);
        let daylight = f64::from(self.daylight);
        let light = glimpse(cell, &self.rules.lights, daylight, |pos| loader.block(pos));
        let rules = self.rules.spawning.rules.iter();
        !(rules.filter(|rule| rule.kind == mob.kind)).any(|rule| {
            let at_home = || !rule.def.caves || self.is_in_a_cave(cell, loader);
            away < rule.def.distance.0
                || rule.is_its_hour(self.is_day()) && rule.likes_light(light) && at_home()
        })
    }

    /// Each is looked at once a second.
    pub(super) fn vanish_tick(&mut self, loader: &ColumnLoader) {
        let Some(player) = self.player_body().map(|body| body.position) else {
            return;
        };
        let second = u64::from(TICKS_PER_SECOND);
        let gone: Vec<Entity> = (self.ecs.mobs.iter())
            .filter(|(entity, _)| {
                (self.tick.wrapping_add(entity.index() as u64)).is_multiple_of(second)
            })
            .filter_map(|(entity, mob)| Some((entity, self.vanishing(mob)?)))
            .filter(|&(entity, vanishing)| {
                let Some(body) = self.ecs.bodies.get(entity) else {
                    return false;
                };
                let away = body.position.distance(player);
                let luck = self.lot(self.tick, entity.to_bits()).unit();
                let due = |after: f32| luck * after < 1.0;
                let left = away > vanishing.from && due(vanishing.after);
                let lost = || {
                    (vanishing.misplaced).is_some_and(due)
                        && self.is_misplaced(entity, away, loader)
                };
                away > vanishing.beyond || (left || lost()) && !self.is_watched(loader, body)
            })
            .map(|(entity, _)| entity)
            .collect();
        for entity in gone {
            self.remove_mob(entity);
        }
    }
}
