//! What inventories ask of the rules.

use super::BlockRules;
use strata_core::content::{EquipSlot, ItemId};
use strata_core::inventory::ItemRules;

impl ItemRules for BlockRules {
    fn max_stack(&self, item: ItemId) -> u16 {
        self.items.max_stack(item)
    }

    fn durability(&self, item: ItemId) -> Option<u16> {
        self.items.durability(item)
    }

    fn equip(&self, item: ItemId) -> Option<EquipSlot> {
        self.items.equip(item)
    }

    fn remainder(&self, item: ItemId) -> Option<ItemId> {
        self.items.remainder(item)
    }

    fn takes_dye(&self, item: ItemId) -> bool {
        self.banners.is_gear(item)
    }
}
