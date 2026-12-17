//! Grills (the campfire): food laid on with a right click cooks with no fuel, a few
//! pieces at once, then pops out on top. What is laid on keeps cooking in the block
//! entity (its slots and, in its data, the ticks spent on each); a grill put out or
//! broken lets go of it.

use super::Game;
use super::containers::{BlockEntity, block_centre};
use crate::loader::ColumnLoader;
use glam::DVec3;
use std::sync::{Arc, LazyLock};
use strata_core::content::ItemId;
use strata_core::cooking::{Cooking, Grill};
use strata_core::coords::BlockPos;
use strata_core::id::Identifier;
use strata_core::inventory::{Container, DataValue, ItemStack};

/// Ticks spent cooking, one per slot, in the block entity's data.
static PROGRESS: LazyLock<Option<Identifier>> =
    LazyLock::new(|| Identifier::new("strata", "grill_progress").ok());
/// Upward push of a piece of food done.
const POP: f64 = 0.2;

/// Whether a block entity is a grill's (it keeps the ticks of its pieces).
pub(super) fn is_grill_entity(entity: &BlockEntity) -> bool {
    (PROGRESS.as_ref()).is_some_and(|key| entity.data.get(key).is_some())
}

/// The entity fitted to `grill`: as many slots (pieces beyond go to `out`, uncooked) and
/// one tick count per slot, changed in place.
fn fit<'a>(
    entity: &'a mut BlockEntity,
    grill: &Grill,
    out: &mut Vec<ItemStack>,
) -> Option<(&'a mut Container, &'a mut Vec<DataValue>)> {
    let slots = usize::from(grill.slots);
    if entity.container.len() != slots {
        out.extend(entity.container.resize(slots));
    }
    let key = PROGRESS.as_ref()?;
    if !matches!(entity.data.get(key), Some(DataValue::List(_))) {
        entity.data.set(key.clone(), DataValue::List(Vec::new()));
    }
    let BlockEntity {
        container, data, ..
    } = entity;
    let Some(DataValue::List(ticks)) = data.0.get_mut(key) else {
        return None;
    };
    if ticks.len() != slots {
        ticks.resize(slots, DataValue::Int(0));
    }
    Some((container, ticks))
}

/// One tick of cooking: pieces done, and pieces the grill does not cook, go to `out`.
fn cook(entity: &mut BlockEntity, grill: &Grill, cooking: &Cooking, out: &mut Vec<Cooked>) {
    let mut uncooked = Vec::new();
    let Some((container, ticks)) = fit(entity, grill, &mut uncooked) else {
        return;
    };
    out.extend(uncooked.into_iter().map(Cooked::Raw));
    for (slot, spent) in container.slots.iter_mut().zip(ticks.iter_mut()) {
        let Some(stack) = slot.as_ref() else {
            continue;
        };
        let Some(recipe) = cooking.grilled(grill, stack.item) else {
            out.extend(slot.take().map(Cooked::Raw));
            *spent = DataValue::Int(0);
            continue;
        };
        let ticks = match spent {
            DataValue::Int(t) => u32::try_from(*t).unwrap_or(0) + 1,
            _ => 1,
        };
        if ticks >= grill.cook_ticks(recipe) {
            *slot = None;
            *spent = DataValue::Int(0);
            out.push(Cooked::Done(recipe.result, recipe.count));
        } else {
            *spent = DataValue::Int(i64::from(ticks));
        }
    }
}

/// What leaves a grill: a piece cooked (item, count) or one let go of as it was.
enum Cooked {
    Done(ItemId, u16),
    Raw(ItemStack),
}

impl Game {
    /// Right click on a grill with food it cooks: one piece is laid on a free place.
    /// `false` when the block is no grill or the hand holds nothing it cooks.
    pub(super) fn use_grill(&mut self, loader: &ColumnLoader, pos: BlockPos) -> bool {
        let cooking = Arc::clone(&self.rules.cooking);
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
        let entity = self.block_entities.entry(pos).or_default();
        let mut excess = Vec::new();
        let Some((container, ticks)) = fit(entity, grill, &mut excess) else {
            return true;
        };
        let free = container.slots.iter().position(Option::is_none);
        if let Some(free) = free {
            ticks[free] = DataValue::Int(0);
            container.slots[free] = Some(ItemStack::new(item, 1, &self.rules));
        }
        self.pop_out(pos, excess);
        if free.is_some() {
            self.grills.insert(pos);
            self.consume_held();
        }
        true
    }

    /// Cooks one tick on every grill holding food whose column is loaded.
    pub(super) fn grills_tick(&mut self, loader: &ColumnLoader) {
        if self.grills.is_empty() {
            return;
        }
        let cooking = Arc::clone(&self.rules.cooking);
        let (mut cooked, mut out, mut emptied) = (Vec::new(), Vec::new(), Vec::new());
        for &pos in &self.grills {
            let Some(block) = loader.block(pos) else {
                continue;
            };
            let grill = cooking.grill(block);
            let (Some(grill), Some(entity)) = (grill, self.block_entities.get_mut(&pos)) else {
                emptied.push(pos);
                continue;
            };
            cook(entity, grill, &cooking, &mut cooked);
            out.extend(cooked.drain(..).map(|piece| (pos, piece)));
            if entity.container.is_empty() {
                emptied.push(pos);
            }
        }
        for pos in emptied {
            self.grills.remove(&pos);
            if self
                .block_entities
                .get(&pos)
                .is_some_and(|e| e.container.is_empty())
            {
                self.block_entities.remove(&pos);
            }
        }
        for (pos, piece) in out {
            let stack = match piece {
                Cooked::Done(item, count) => {
                    self.progress(strata_core::advancement::Event::Grilled(item));
                    ItemStack::new(item, count, &self.rules)
                }
                Cooked::Raw(stack) => stack,
            };
            self.pop_out(pos, [stack]);
        }
    }

    /// Pieces leaving the grill at `pos` jump out on top of it.
    fn pop_out(&mut self, pos: BlockPos, stacks: impl IntoIterator<Item = ItemStack>) {
        let top = block_centre(pos) + DVec3::Y * 0.5;
        for stack in stacks {
            self.spawn_drop(stack, top, DVec3::Y * POP);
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
