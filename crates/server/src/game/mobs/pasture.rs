//! The land creatures live on: food lying on the ground, and what grows again
//! (`strata_core::regrowth`). Both look at a bounded number of things in a tick.

use super::Game;
use crate::ecs::Entity;
use crate::game::minds::{Bite, MobGrid, by_cell};
use crate::loader::ColumnLoader;
use strata_core::content::{BlockId, ItemId};
use strata_core::coords::{BlockPos, ColumnPos, SECTION_SIZE};
use strata_core::light::MAX_LIGHT;
use strata_core::rng::Rng;
use strata_core::updates::BlockChange;

/// Ticks between two looks at the food on the ground.
const FOOD_EVERY: u64 = 10;
/// Ticks between two lists of the changed land.
const LAND_EVERY: u64 = 100;
/// Each changed column has one place looked at in this many ticks, while they are few.
const TURN: usize = 4;
const PLACES_PER_TICK: usize = 16;

#[derive(Debug, Default)]
pub struct Pasture {
    /// Blocks eaten in this tick.
    pub bites: Vec<Bite>,
    /// What some creature eats, lying on the ground.
    pub food: MobGrid,
    /// Changed columns around, and the next one to look at.
    changed: Vec<ColumnPos>,
    next: usize,
}

impl Pasture {
    /// The changed columns whose turn it is.
    fn due(&mut self, tick: u64) -> Vec<ColumnPos> {
        let columns = self.changed.len();
        let wanted = match columns {
            0..TURN => usize::from(tick.is_multiple_of(TURN as u64)) * columns,
            _ => columns / TURN,
        };
        let wanted = wanted.min(PLACES_PER_TICK);
        let due = (self.changed.iter().cycle().skip(self.next))
            .take(wanted)
            .copied()
            .collect();
        self.next = (self.next + wanted) % columns.max(1);
        due
    }
}

impl Game {
    pub(super) fn pasture_tick(
        &mut self,
        loader: &mut ColumnLoader,
        changes: &mut Vec<BlockChange>,
    ) {
        if self.tick.is_multiple_of(FOOD_EVERY) {
            let foods = &self.rules.husbandry.foods;
            let drops = (self.ecs.drops.iter())
                .filter(|(_, drop)| foods.contains(&drop.stack.item))
                .map(|(entity, drop)| (entity, drop.body.position));
            self.pasture.food = by_cell(drops);
        }
        self.regrow(loader, changes);
    }

    /// One of a stack on the ground is gone; whether there was any.
    pub(in crate::game) fn take_food(&mut self, food: Entity, item: ItemId) -> bool {
        let Some(drop) = (self.ecs.drops.get_mut(food)).filter(|drop| drop.stack.item == item)
        else {
            return false;
        };
        drop.stack.count = drop.stack.count.saturating_sub(1);
        if drop.stack.count == 0 {
            self.remove_drop(food);
        }
        true
    }

    fn regrow(&mut self, loader: &mut ColumnLoader, changes: &mut Vec<BlockChange>) {
        if !self.creatures_change_blocks || self.rules.husbandry.regrowths.is_empty() {
            return;
        }
        if self.tick.is_multiple_of(LAND_EVERY) {
            self.pasture.changed = loader.changed_columns();
        }
        for pos in self.pasture.due(self.tick) {
            let salt = (u64::from(pos.x as u32) << 32) | u64::from(pos.z as u32);
            let mut rng = self.lot(self.tick, salt);
            if let Some((pos, block)) = self.grown_place(loader, pos, &mut rng) {
                self.set_block(loader, pos, block, changes);
            }
        }
    }

    /// A place of the column drawn at random, and what it becomes if it does.
    fn grown_place(
        &self,
        loader: &ColumnLoader,
        column: ColumnPos,
        rng: &mut Rng,
    ) -> Option<(BlockPos, BlockId)> {
        let inside = |rng: &mut Rng| i32::from(rng.count((0, SECTION_SIZE as u16 - 1)));
        let (x, z) = (inside(rng), inside(rng));
        let top = loader.column(column)?.top();
        let open =
            |y: i32| BlockPos::new(column.x * SECTION_SIZE + x, y, column.z * SECTION_SIZE + z);
        // Under leaves too, but not under a roof nor water.
        let ground = (0..top).rev().map(open).find(|&pos| {
            let block = loader.block(pos).unwrap_or(BlockId::AIR);
            self.rules.lights.opacity(block) >= MAX_LIGHT || self.rules.liquid(block).is_some()
        })?;
        let growth = self.rules.husbandry.regrowths.get(&loader.block(ground)?)?;
        let above = loader.block(BlockPos {
            y: ground.y + 1,
            ..ground
        })?;
        if rng.unit() >= growth.chance || !self.rules.shape(above).is_empty() {
            return None;
        }
        let around =
            (-1..=1).flat_map(|x| (-1..=1).flat_map(move |y| (-1..=1).map(move |z| (x, y, z))));
        let seeded = around.into_iter().any(|(x, y, z)| {
            let beside = BlockPos::new(ground.x + x, ground.y + y, ground.z + z);
            (loader.block(beside)).is_some_and(|block| growth.beside.contains(&block))
        });
        seeded.then_some((ground, growth.becomes))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::BTreeMap;

    #[test]
    fn every_changed_column_has_its_turn() {
        for columns in [1, 3, 4, 40, 64, 100, 257] {
            let mut pasture = Pasture {
                changed: (0..columns).map(|x| ColumnPos { x, z: 0 }).collect(),
                ..Pasture::default()
            };
            let mut looks = BTreeMap::new();
            for tick in 0..400 {
                let due = pasture.due(tick);
                assert!(due.len() <= PLACES_PER_TICK);
                (due.iter()).for_each(|pos| *looks.entry(pos.x).or_insert(0) += 1);
            }
            assert_eq!(looks.len(), columns as usize, "all of {columns}");
            let (least, most) = (looks.values().min(), looks.values().max());
            assert!(
                most.zip(least)
                    .is_some_and(|(most, least)| most - least <= 1)
            );
        }
    }
}
