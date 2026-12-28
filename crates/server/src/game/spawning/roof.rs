//! The surface and the caves share the creatures of a category (`SpawnCategory::apart`): by
//! night, those of the caves under the player must not leave the surface empty.

use super::Game;
use crate::clock::TICKS_PER_SECOND;
use crate::ecs::Entity;
use crate::loader::ColumnLoader;
use glam::DVec3;
use strata_core::coords::BlockPos;
use strata_core::light::MAX_LIGHT;

impl Game {
    /// Whether something opaque is above, however high: a cave, a building, not a tree.
    pub(crate) fn is_roofed(&self, at: DVec3, loader: &ColumnLoader) -> bool {
        let feet = at.floor().as_ivec3();
        let cell = BlockPos::new(feet.x, feet.y, feet.z);
        let top = (loader.column(cell.column())).map_or(0, strata_core::chunk::Column::top);
        (cell.y + 1..top).any(|y| {
            let above = loader.block(BlockPos { y, ..cell });
            above.is_some_and(|block| self.rules.lights.opacity(block) == MAX_LIGHT)
        })
    }

    fn player_roofed(&self, loader: &ColumnLoader) -> bool {
        (self.player_body()).is_some_and(|body| self.is_roofed(body.position, loader))
    }

    /// How many of a category may be on the other side of a roof, and how many are.
    fn apart(&self, category: usize, loader: &ColumnLoader) -> Option<(u32, u32)> {
        let apart = self.rules.spawning.category(category)?.apart?;
        let most = (self.share_here(category) as f32 * apart).ceil() as u32;
        let side = self.player_roofed(loader);
        let there = |entity| {
            let body = self.ecs.bodies.get(entity);
            body.is_some_and(|body| self.is_roofed(body.position, loader) != side)
        };
        let counted = self.ecs.mobs.iter().filter(|(entity, mob)| {
            self.rules.spawning.category_of(mob.kind) == Some(category)
                && !mob.is_kept()
                && there(*entity)
        });
        Some((most, counted.count() as u32))
    }

    /// Where the next group must be: with the player, once the other side has enough.
    pub(super) fn side_wanted(&self, category: usize, loader: &ColumnLoader) -> Option<bool> {
        let (most, there) = self.apart(category, loader)?;
        (there >= most).then(|| self.player_roofed(loader))
    }

    /// Counts once a second those who are too many: they keep others from coming near the
    /// player. A smaller setting, or a home around, sends nobody away.
    pub(super) fn roof_tick(&mut self, loader: &ColumnLoader) {
        if !self.tick.is_multiple_of(u64::from(TICKS_PER_SECOND)) {
            return;
        }
        let surplus = (0..self.rules.spawning.categories.len()).map(|category| {
            let apart = self.apart(category, loader);
            apart.map_or(0, |(most, there)| {
                let here = self.count_of(category).saturating_sub(there);
                let due = self.share_here(category).saturating_sub(most);
                there.saturating_sub(most).min(due.saturating_sub(here))
            })
        });
        self.population.surplus = surplus.collect();
    }

    /// Whether it is one of those too many. Near the player it stays, as the misplaced do.
    pub(super) fn is_surplus(&self, entity: Entity, away: f64, loader: &ColumnLoader) -> bool {
        let spawning = &self.rules.spawning;
        let kind = self.ecs.mobs.get(entity).map(|mob| mob.kind);
        let category = kind.and_then(|kind| spawning.category_of(kind));
        let some = category.and_then(|category| self.population.surplus.get(category));
        let near = (spawning.rules.iter())
            .filter(|rule| Some(rule.kind) == kind)
            .any(|rule| away < rule.def.distance.0);
        some.is_some_and(|&surplus| surplus > 0)
            && !near
            && self.ecs.bodies.get(entity).is_some_and(|body| {
                self.is_roofed(body.position, loader) != self.player_roofed(loader)
            })
    }
}
