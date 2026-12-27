//! Creatures left behind go away, if their category says so and nobody cares about them.

use super::Game;
use crate::clock::TICKS_PER_SECOND;
use crate::ecs::{Entity, Mob};
use crate::loader::ColumnLoader;
use strata_core::spawning::Vanishing;

impl Game {
    /// How it goes away once left behind, if it ever does.
    pub(in crate::game) fn vanishing(&self, mob: &Mob) -> Option<Vanishing> {
        let spawning = &self.rules.spawning;
        let category = spawning.category(spawning.category_of(mob.kind)?)?;
        category.vanishes.filter(|_| !mob.is_kept())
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
                let leaves = || {
                    let luck = self.lot(self.tick, entity.to_bits()).unit();
                    luck * vanishing.after < 1.0 && !self.is_watched(loader, body)
                };
                away > vanishing.beyond || away > vanishing.from && leaves()
            })
            .map(|(entity, _)| entity)
            .collect();
        for entity in gone {
            self.remove_mob(entity);
        }
    }
}
