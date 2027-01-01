//! How many creatures of a category there may be: its share of the setting « Most
//! creatures », less around a home, more where the world is more dangerous.

use super::{FARMED, Game, SMALL_FARM};
use crate::ecs::Mob;
use glam::DVec3;

impl Game {
    /// How many of a category there are; those someone cares about are not counted.
    pub(crate) fn count_of(&self, category: usize) -> u32 {
        let counted = |mob: &Mob| {
            self.rules.spawning.category_of(mob.kind) == Some(category) && !mob.is_kept()
        };
        (self.ecs.mobs.iter())
            .filter(|(_, mob)| counted(mob))
            .count() as u32
    }

    /// Its own share, less of it where the player is among lights and buildings: too many of
    /// the others take nothing from it. What danger adds only fills what the setting leaves,
    /// and nobody comes past the setting because of it.
    pub(in crate::game) fn room_for(&self, category: usize) -> u32 {
        let count = self.count_of(category);
        let room = self.share_here(category).saturating_sub(count);
        let room = match self.is_swollen() {
            false if room == 0 => 0,
            swollen => {
                let own = match swollen {
                    true => 0,
                    false => self.own_share(category).saturating_sub(count),
                };
                room.min(own.max(self.spare()))
            }
        };
        room.min(self.farm_room(Some(category)))
    }

    /// Whether danger has brought more of a category than its own share.
    fn is_swollen(&self) -> bool {
        (0..self.rules.spawning.categories.len())
            .filter(|&category| self.wildest_share(category) > 1.0)
            .any(|category| self.count_of(category) > self.own_share(category))
    }

    /// What is left of the setting once all those that came by themselves are counted.
    fn spare(&self) -> u32 {
        let all = (0..self.rules.spawning.categories.len()).map(|category| self.count_of(category));
        self.population.most.saturating_sub(all.sum())
    }

    fn own_share(&self, category: usize) -> u32 {
        (self.rules.spawning).limit(category, self.population.most)
    }

    /// How many more of a category there may be, raised ones included: taking care of those
    /// that come does not bring others for ever.
    pub(in crate::game) fn farm_room(&self, category: Option<usize>) -> u32 {
        let spawning = &self.rules.spawning;
        let share = category.map_or(0, |index| spawning.limit(index, self.population.most));
        let all = (self.ecs.mobs.iter())
            .filter(|(_, mob)| spawning.category_of(mob.kind) == category)
            .count() as u32;
        (share * FARMED).max(SMALL_FARM).saturating_sub(all)
    }

    /// How many of a category there may be where the player is.
    pub(super) fn share_here(&self, category: usize) -> u32 {
        let here = self.player_body().map_or(DVec3::ZERO, |body| body.position);
        let share = f64::from(self.own_share(category));
        (share * f64::from(self.wild_share(category, here))).round() as u32
    }
}
