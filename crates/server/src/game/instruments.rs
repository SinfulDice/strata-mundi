//! A compass is turned toward a kind of landmark, a book is written and signed: both
//! kept in the item's data.

use super::Game;
use strata_core::book::{Book, set_compass_target};
use strata_core::content::{BookKind, Instrument};
use strata_core::id::Identifier;
use strata_core::inventory::OFFHAND;
use strata_protocol::commands::Feedback;
use strata_protocol::{COMPASS_TARGETS, ServerMessage};

impl Game {
    /// The compass in `slot` (the hand or the off hand) points to `target` from now on;
    /// anything else is ignored.
    pub(super) fn turn_compass(&mut self, slot: u16, target: Identifier) {
        let slot = usize::from(slot);
        let known = COMPASS_TARGETS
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
        let place = format!("landmark-{}-{}", target.namespace(), target.name());
        self.with_inventory(|inventory, _| {
            if let Some(Some(stack)) = inventory.slots.slots.get_mut(slot) {
                set_compass_target(&mut stack.data, target);
            }
        });
        let notice = Feedback::ok("compass-turned", &[("place", place)]);
        self.messages.push(ServerMessage::Notice(notice));
    }
}

/// The author of books signed before the client told the player's name.
const UNNAMED: &str = "Player";
/// Longest player name kept.
const MAX_NAME_CHARS: usize = 32;

impl Game {
    /// The name signed on books: the client's setting, bounded, never blank.
    pub fn set_player_name(&mut self, name: &str) {
        let name: String = name.chars().filter(|c| !c.is_control()).collect();
        let name: String = name.trim().chars().take(MAX_NAME_CHARS).collect();
        self.player_name = if name.is_empty() {
            UNNAMED.to_owned()
        } else {
            name
        };
    }

    pub fn player_name(&self) -> &str {
        if self.player_name.is_empty() {
            UNNAMED
        } else {
            &self.player_name
        }
    }

    /// The writable book in `slot` (the hand or the off hand, alone in its slot) gets
    /// `pages`, bounded; with a `title` that is not blank, it becomes its signed item,
    /// read only, with the player's name as author.
    pub(super) fn write_book(&mut self, slot: u16, pages: Vec<String>, title: Option<String>) {
        let slot = usize::from(slot);
        if slot != self.selected() && slot != OFFHAND {
            return;
        }
        let held = (self.ecs.inventories.get(self.player))
            .and_then(|inventory| inventory.slots.get(slot))
            .filter(|stack| stack.count == 1)
            .map(|stack| stack.item);
        let kind = held.and_then(|item| self.rules.items().get(item)?.utility.book);
        let Some(BookKind::Writable(signed)) = kind else {
            return;
        };
        let author = title.as_ref().map(|_| self.player_name().to_owned());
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
