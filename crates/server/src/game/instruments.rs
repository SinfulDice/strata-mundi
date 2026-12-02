//! A compass is turned toward a kind of landmark, a book is written and signed: both
//! kept in the item's data.

use super::Game;
use super::landmarks::{BED, SPAWN};
use strata_core::book::{Book, set_compass_target};
use strata_core::content::{BookKind, Instrument};
use strata_core::id::Identifier;
use strata_core::inventory::OFFHAND;
use strata_protocol::BookSignature;

impl Game {
    /// The compass in `slot` (the hand or the off hand) points to `target` from now on;
    /// anything else is ignored.
    pub(super) fn turn_compass(&mut self, slot: u16, target: Identifier) {
        let slot = usize::from(slot);
        let known = [SPAWN, BED]
            .into_iter()
            .any(|(space, name)| target.namespace() == space && target.name() == name);
        let in_hand = slot == self.selected() || slot == OFFHAND;
        if !known || !in_hand {
            return;
        }
        let held = (self.ecs.inventories.get(self.player))
            .and_then(|inventory| inventory.slots.get(slot))
            .map(|stack| stack.item);
        let compass = held.and_then(|item| self.rules.items().get(item)?.utility.instrument);
        if compass != Some(Instrument::Compass) {
            return;
        }
        self.with_inventory(|inventory, _| {
            if let Some(Some(stack)) = inventory.slots.slots.get_mut(slot) {
                set_compass_target(&mut stack.data, target);
            }
        });
    }
}

impl Game {
    /// The writable book in `slot` (the hand or the off hand) gets `pages`, bounded; with
    /// `sign` (a title that is not blank), it becomes its signed item, read only.
    pub(super) fn write_book(
        &mut self,
        slot: u16,
        pages: Vec<String>,
        sign: Option<BookSignature>,
    ) {
        let slot = usize::from(slot);
        if slot != self.selected() && slot != OFFHAND {
            return;
        }
        let held = (self.ecs.inventories.get(self.player))
            .and_then(|inventory| inventory.slots.get(slot))
            .map(|stack| stack.item);
        let kind = held.and_then(|item| self.rules.items().get(item)?.utility.book);
        let Some(BookKind::Writable(signed)) = kind else {
            return;
        };
        let (title, author) = sign.map_or((None, None), |s| (Some(s.title), Some(s.author)));
        let book = Book {
            pages,
            title,
            author,
            generation: 0,
        }
        .bounded();
        let signing = book.title.as_ref().is_some_and(|title| !title.is_empty());
        if book.title.is_some() && !signing {
            return;
        }
        self.with_inventory(|inventory, _| {
            if let Some(Some(stack)) = inventory.slots.slots.get_mut(slot) {
                stack.data = Default::default();
                book.write(&mut stack.data);
                if signing {
                    stack.item = signed;
                }
            }
        });
    }
}
