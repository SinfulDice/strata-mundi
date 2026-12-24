//! The appearance panel of the inventory: what shows instead of the pieces worn, and the
//! pieces the player hides.

use super::SlotsModel;
use strata_core::content::EquipSlot;
use strata_core::inventory::{LOOKS, slot_look};
use strata_protocol::InventoryRequest;

fn piece_key(piece: EquipSlot) -> &'static str {
    match piece {
        EquipSlot::Head => "ui-look-head",
        EquipSlot::Chest => "ui-look-chest",
        EquipSlot::Legs => "ui-look-legs",
        EquipSlot::Feet => "ui-look-feet",
        EquipSlot::Cloak => "ui-look-cloak",
        EquipSlot::Amulet => "ui-look-amulet",
        EquipSlot::Belt => "ui-look-belt",
        EquipSlot::Back => "ui-look-back",
        EquipSlot::Ring => "ui-inventory-ring",
    }
}

/// The piece the button `id` shows or hides.
fn piece_of(id: &str) -> Option<EquipSlot> {
    id.starts_with("ui-look-")
        .then(|| EquipSlot::SEEN.into_iter().find(|p| piece_key(*p) == id))?
}

impl SlotsModel<'_> {
    fn is_hidden(&self, piece: EquipSlot) -> bool {
        self.inventory.inventory().hidden.contains(&piece)
    }

    /// « Head: shown ».
    pub(super) fn look_text(&self, id: &str) -> Option<String> {
        let piece = piece_of(id)?;
        let key = match self.is_hidden(piece) {
            true => "ui-look-hidden",
            false => "ui-look-shown",
        };
        let args = [("piece", self.tr(id))];
        let tr = &self.content.translations;
        Some(tr.text_with(self.language, key, &args))
    }

    /// `true` if `id` is one of the buttons that hide a piece.
    pub(super) fn toggle_look(&mut self, id: &str) -> bool {
        let Some(piece) = piece_of(id) else {
            return false;
        };
        let hidden = !self.is_hidden(piece);
        self.inventory
            .request(InventoryRequest::HidePiece { piece, hidden });
        true
    }

    /// What goes in an empty look slot.
    pub(in crate::screens) fn look_slot_tip(&self, index: usize) -> Option<String> {
        let slot = LOOKS.start + index;
        if self.inventory.stack(slot).is_some() {
            return None;
        }
        let args = [("piece", self.tr(piece_key(slot_look(slot)?)))];
        let tr = &self.content.translations;
        Some(tr.text_with(self.language, "ui-look-slot", &args))
    }
}

/// Texts chosen here rather than in `inventory.ron`.
#[cfg(test)]
pub fn translation_keys() -> impl Iterator<Item = &'static str> {
    let fixed = ["ui-look-hidden", "ui-look-shown", "ui-look-slot"];
    EquipSlot::SEEN.map(piece_key).into_iter().chain(fixed)
}
