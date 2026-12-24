//! What shows of the player's equipment: the pieces worn, unless another one lies in the
//! look slot beside them, or the player hides them. Looks never protect nor wear out.

use super::container::{BACK, PLAYER_SLOTS, PlayerInventory, slot_equip};
use super::stack::ItemStack;
use crate::content::EquipSlot;
use std::ops::Range;
use std::sync::LazyLock;

/// Pieces shown instead of those worn (`EquipSlot::LOOKS` order); saves from before them
/// have 47 slots and get these empty.
pub const LOOKS: Range<usize> = 47..52;

/// The slot of each piece of `EquipSlot::SEEN` that is worn.
static WORN: LazyLock<[Option<usize>; EquipSlot::SEEN.len()]> = LazyLock::new(|| {
    EquipSlot::SEEN.map(|piece| (0..PLAYER_SLOTS).find(|&slot| slot_equip(slot) == Some(piece)))
});

/// The kind of piece slot `index` takes, for a look slot.
pub fn slot_look(index: usize) -> Option<EquipSlot> {
    let place = index.checked_sub(LOOKS.start)?;
    EquipSlot::LOOKS.get(place).copied()
}

impl PlayerInventory {
    /// Shows or hides a piece; `false` for one that never shows (a ring).
    pub fn hide(&mut self, piece: EquipSlot, hidden: bool) -> bool {
        let shows = EquipSlot::SEEN.contains(&piece);
        self.hidden.retain(|other| *other != piece);
        if shows && hidden {
            self.hidden.push(piece);
        }
        shows
    }

    /// The stack that shows for each piece, in the order of `EquipSlot::SEEN`. A broken
    /// piece has fallen apart, but may still be shown on purpose.
    pub fn seen(&self) -> [Option<&ItemStack>; EquipSlot::SEEN.len()] {
        let mut pieces = EquipSlot::SEEN.into_iter().zip(WORN.iter());
        std::array::from_fn(|_| {
            let (piece, slot) = pieces.next()?;
            if self.hidden.contains(&piece) {
                return None;
            }
            let look = LOOKS.zip(EquipSlot::LOOKS).find(|(_, look)| *look == piece);
            let look = look.and_then(|(slot, _)| self.slots.get(slot));
            let worn = || self.slots.get((*slot)?).filter(|stack| !stack.is_broken());
            look.or_else(worn)
        })
    }
}

const _: () = assert!(LOOKS.start == BACK + 1 && LOOKS.end == PLAYER_SLOTS);
const _: () = assert!(LOOKS.end - LOOKS.start == EquipSlot::LOOKS.len());
