//! What inventories ask of the rules.

use super::BlockRules;
use strata_core::content::{BlockId, EquipSlot, ItemId};
use strata_core::id::Identifier;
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

impl BlockRules {
    /// The item of the block family `name` (the statistics count blocks by family).
    pub fn family_item(&self, name: &Identifier) -> Option<ItemId> {
        let index = self
            .block_names
            .iter()
            .position(|n| n.as_ref() == Some(name))?;
        self.block_item(BlockId(u16::try_from(index).ok()?))
    }

    /// The name of `block`'s family (a lying log is a log).
    pub fn block_name(&self, block: BlockId) -> Option<&Identifier> {
        self.block_names.get(usize::from(block.0))?.as_ref()
    }
}
