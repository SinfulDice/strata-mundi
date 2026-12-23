//! Shelves and flower pots: one thing per place, put there and taken back by hand, shown
//! to everyone. They are kept in the block entity: broken, the block gives them back.

use super::Game;
use super::containers::block_centre;
use crate::loader::ColumnLoader;
use glam::DVec3;
use strata_core::advancement::{Event, Furnishing};
use strata_core::content::{Axis, Form, FormKind, ItemId};
use strata_core::coords::BlockPos;
use strata_core::inventory::{ItemStack, clear_empty};
use strata_core::shape::UNIT;

impl Game {
    /// Right click on a shelf or a pot: takes back what is in the place aimed at, or
    /// puts one of the held items there.
    pub(super) fn use_shelf(
        &mut self,
        loader: &ColumnLoader,
        pos: BlockPos,
        form: Form,
        at: [u8; 3],
    ) {
        let allowed = loader.block(pos).is_some_and(|block| self.may_break(block));
        let place = aimed_place(form, at);
        let occupied = (self.block_entities.get(&pos))
            .and_then(|entity| entity.container.slots.get(place))
            .is_some_and(Option::is_some);
        let fits = self
            .held_stack()
            .is_some_and(|stack| form.kind != FormKind::Pot || self.is_potted(stack.item));
        if !allowed || !(occupied || fits) || !self.take_action() {
            return;
        }
        if occupied {
            self.take_from_shelf(pos, place);
        } else {
            self.put_on_shelf(pos, form, place);
        }
        self.show(loader, pos);
    }

    fn is_potted(&self, item: ItemId) -> bool {
        self.rules.potted.contains(&item)
    }

    fn take_from_shelf(&mut self, pos: BlockPos, place: usize) {
        let Some(entity) = self.block_entities.get_mut(&pos) else {
            return;
        };
        let taken = entity.container.slots.get_mut(place).and_then(Option::take);
        if entity.container.is_empty() {
            self.block_entities.remove(&pos);
        }
        self.give_back(taken.into_iter().collect());
    }

    fn put_on_shelf(&mut self, pos: BlockPos, form: Form, place: usize) {
        let keeps = self.is_creative();
        let laid = self.with_inventory(|inventory, _| {
            let slot = inventory.selected_slot_mut();
            let one = match keeps {
                true => slot.clone().map(|stack| ItemStack { count: 1, ..stack }),
                false => slot.as_mut().and_then(|stack| stack.take(1)),
            };
            clear_empty(slot);
            one
        });
        let Some(laid) = laid.flatten() else {
            return;
        };
        let entity = self.block_entities.entry(pos).or_default();
        let cut = entity.container.resize(form.kind.places());
        let refused = match entity.container.slots.get_mut(place) {
            Some(slot) => slot.replace(laid),
            None => Some(laid),
        };
        for stack in cut.into_iter().chain(refused) {
            self.spawn_drop(stack, block_centre(pos), DVec3::ZERO);
        }
        let full = (self.block_entities.get(&pos))
            .is_some_and(|entity| entity.container.slots.iter().all(Option::is_some));
        if full {
            self.progress(Event::Furnished(match form.kind {
                FormKind::Pot => Furnishing::PotPlant,
                _ => Furnishing::FillShelf,
            }));
        }
    }
}

/// The place aimed at, counted along the block.
fn aimed_place(form: Form, at: [u8; 3]) -> usize {
    let along = match form.back().map(|side| side.axis()) {
        Some(Axis::X) => at[2],
        _ => at[0],
    };
    let places = form.kind.places().max(1);
    (usize::from(along) * places / usize::from(UNIT)).min(places - 1)
}
