//! Right click in the air with a compass: it turns to the next kind of landmark (the
//! spawn point, then the bed), a choice kept in the item by the server.

use crate::inventory::ClientInventory;
use strata_core::book::compass_target;
use strata_core::content::{Content, Instrument};
use strata_core::id::Identifier;
use strata_protocol::InventoryRequest;

/// The landmarks a compass can point to, in turning order (the first by default).
pub const COMPASS_TARGETS: [(&str, &str); 2] = [("strata", "spawn"), ("strata", "bed")];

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
