//! Grills (the campfire): food laid on with a right click cooks with no fuel, a few
//! pieces at once, then pops out on top. What is laid on keeps cooking in the block
//! entity (its slots and, in its data, the ticks spent on each); a grill put out or
//! broken lets go of it.

use super::Game;
use super::containers::{BlockEntity, block_centre};
use crate::loader::ColumnLoader;
use glam::DVec3;
use strata_core::coords::BlockPos;
use strata_core::id::Identifier;
use strata_core::inventory::{Container, DataValue, ItemStack};

/// Ticks spent cooking, one per slot, in the block entity's data.
const PROGRESS: (&str, &str) = ("strata", "grill_progress");
/// Upward push of a piece of food done.
const POP: f64 = 0.2;

fn progress_key() -> Option<Identifier> {
    Identifier::new(PROGRESS.0, PROGRESS.1).ok()
}

/// Whether a block entity is a grill's (it keeps the ticks of its pieces).
pub(super) fn is_grill_entity(entity: &BlockEntity) -> bool {
    progress_key().is_some_and(|key| entity.data.get(&key).is_some())
}

fn progress(entity: &BlockEntity) -> Vec<u32> {
    let list = progress_key().and_then(|key| entity.data.get(&key).cloned());
    let Some(DataValue::List(values)) = list else {
        return Vec::new();
    };
    values
        .into_iter()
        .map(|value| match value {
            DataValue::Int(ticks) => u32::try_from(ticks).unwrap_or(0),
            _ => 0,
        })
        .collect()
}

fn set_progress(entity: &mut BlockEntity, ticks: &[u32]) {
    if let Some(key) = progress_key() {
        let values = ticks
            .iter()
            .map(|&t| DataValue::Int(i64::from(t)))
            .collect();
        entity.data.set(key, DataValue::List(values));
    }
}

impl Game {
    /// Right click on a grill with food it cooks: one piece is laid on a free place.
    /// `false` when the block is no grill or the hand holds nothing it cooks.
    pub(super) fn use_grill(&mut self, loader: &ColumnLoader, pos: BlockPos) -> bool {
        let cooking = std::sync::Arc::clone(&self.rules.cooking);
        let Some(grill) = loader.block(pos).and_then(|block| cooking.grill(block)) else {
            return false;
        };
        let Some(item) = self.held_item() else {
            return false;
        };
        if cooking.grilled(grill, item).is_none() {
            return false;
        }
        if !self.in_reach(pos) || !self.take_action() {
            return true;
        }
        let slots = usize::from(grill.slots);
        let entity = self.block_entities.entry(pos).or_insert_with(|| {
            let mut entity = BlockEntity {
                container: Container::new(slots),
                ..BlockEntity::default()
            };
            set_progress(&mut entity, &vec![0; slots]);
            entity
        });
        let Some(free) = entity.container.slots.iter().position(Option::is_none) else {
            return true;
        };
        let mut ticks = progress(entity);
        ticks.resize(slots, 0);
        ticks[free] = 0;
        entity.container.slots[free] = Some(ItemStack::new(item, 1, &self.rules));
        set_progress(entity, &ticks);
        self.grills.insert(pos);
        self.consume_held();
        true
    }

    /// Cooks one tick on every grill holding food whose column is loaded.
    pub(super) fn grills_tick(&mut self, loader: &ColumnLoader) {
        let cooking = std::sync::Arc::clone(&self.rules.cooking);
        let positions: Vec<BlockPos> = self.grills.iter().copied().collect();
        for pos in positions {
            let Some(block) = loader.block(pos) else {
                continue;
            };
            let grill = cooking.grill(block);
            let Some(entity) = self
                .block_entities
                .get_mut(&pos)
                .filter(|_| grill.is_some())
            else {
                self.grills.remove(&pos);
                continue;
            };
            let mut ticks = progress(entity);
            ticks.resize(entity.container.len(), 0);
            let mut done = Vec::new();
            for (slot, spent) in entity.container.slots.iter_mut().zip(ticks.iter_mut()) {
                let recipe = (slot.as_ref()).and_then(|stack| {
                    grill.and_then(|g| Some((g, cooking.grilled(g, stack.item)?)))
                });
                let Some((grill, recipe)) = recipe else {
                    *spent = 0;
                    continue;
                };
                *spent += 1;
                if *spent >= grill.cook_ticks(recipe) {
                    *spent = 0;
                    *slot = None;
                    done.push((recipe.result, recipe.count));
                }
            }
            set_progress(entity, &ticks);
            if entity.container.is_empty() {
                self.grills.remove(&pos);
                self.block_entities.remove(&pos);
            }
            for (item, count) in done {
                let stack = ItemStack::new(item, count, &self.rules);
                let top = block_centre(pos) + DVec3::Y * 0.5;
                self.spawn_drop(stack, top, DVec3::Y * POP);
            }
        }
    }

    /// The grills of restored block entities that still hold food.
    pub(super) fn find_grills(&mut self) {
        self.grills = (self.block_entities.iter())
            .filter(|(_, entity)| is_grill_entity(entity) && !entity.container.is_empty())
            .map(|(&pos, _)| pos)
            .collect();
    }
}
