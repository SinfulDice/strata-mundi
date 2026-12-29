//! Right click with an instrument in hand: a compass (aiming at nothing) turns to the next
//! kind of landmark (the spawn point, then the bed), a choice kept in the item by the
//! server; a book opens; a recipe page or a note is read.

use crate::inventory::ClientInventory;
use strata_core::book::compass_target;
use strata_core::content::{Content, Instrument, ItemId};
use strata_core::id::Identifier;
use strata_protocol::{COMPASS_TARGETS, InventoryRequest};

/// Turns the compass in hand, if one is held; `true` when it did.
pub fn turn_compass(hotbar: &mut ClientInventory, content: &Content) -> bool {
    let slot = hotbar.selected_index();
    let Some(stack) = hotbar.stack(slot) else {
        return false;
    };
    let compass = (content.items.get(stack.item))
        .is_some_and(|item| item.utility.instrument == Some(Instrument::Compass));
    if !compass {
        return false;
    }
    let Some(target) = next_target(compass_target(&stack.data)) else {
        return false;
    };
    hotbar.request(InventoryRequest::TurnCompass {
        slot: u16::try_from(slot).unwrap_or(0),
        target,
    });
    true
}

/// The whistle in hand: a right click calls the companions.
pub fn whistle_in_hand(hotbar: &ClientInventory, content: &Content) -> Option<ItemId> {
    let item = hotbar.selected()?;
    let instrument = content.items.get(item)?.utility.instrument;
    (instrument == Some(Instrument::Whistle)).then_some(item)
}

/// The hotbar slot in hand, if it holds a book (opened by a right click).
pub fn book_in_hand(hotbar: &ClientInventory, content: &Content) -> Option<usize> {
    let slot = hotbar.selected_index();
    let item = hotbar.stack(slot)?.item;
    content.items.get(item)?.utility.book.map(|_| slot)
}

/// Reads the recipe page in hand, if one is held; `true` when it did.
pub fn read_page(hotbar: &mut ClientInventory, content: &Content) -> bool {
    let slot = hotbar.selected_index();
    let page =
        (hotbar.stack(slot)).is_some_and(|stack| content.knowledge.page(stack.item).is_some());
    let Ok(slot) = u16::try_from(slot) else {
        return false;
    };
    if page {
        hotbar.request(InventoryRequest::ReadPage { slot });
    }
    page
}

/// Reads the note in hand, if one is held; `true` when it did (the server answers with
/// the journal opened on it).
pub fn read_note(hotbar: &mut ClientInventory, content: &Content) -> bool {
    let slot = hotbar.selected_index();
    let note = (hotbar.stack(slot))
        .and_then(|stack| content.items.get(stack.item))
        .is_some_and(|item| item.utility.note);
    let Ok(slot) = u16::try_from(slot) else {
        return false;
    };
    if note {
        hotbar.request(InventoryRequest::ReadNote { slot });
    }
    note
}

/// The kind after `current` in `COMPASS_TARGETS` (the second when never turned).
pub fn next_target(current: Option<Identifier>) -> Option<Identifier> {
    let targets: Vec<Identifier> = COMPASS_TARGETS
        .iter()
        .filter_map(|(space, name)| Identifier::new(space, name).ok())
        .collect();
    let index = current
        .and_then(|current| targets.iter().position(|t| *t == current))
        .unwrap_or(0);
    targets.get((index + 1) % targets.len().max(1)).cloned()
}

#[cfg(test)]
#[allow(clippy::unwrap_used)]
mod tests {
    use super::*;

    #[test]
    fn the_compass_turns_from_the_spawn_to_the_bed_and_back() {
        let bed = next_target(None).unwrap();
        assert_eq!(bed.to_string(), "strata:bed");
        assert_eq!(next_target(Some(bed)).unwrap().to_string(), "strata:spawn");
    }
}
