//! Tents and sleeping bags: slept in like a bed (at night, no danger near) without
//! setting the respawn point. A sleeping bag rolls itself up into the sleeper's
//! inventory when the morning comes.

use super::Game;
use crate::loader::ColumnLoader;
use strata_core::content::BlockId;
use strata_core::coords::BlockPos;
use strata_core::inventory::ItemStack;
use strata_core::updates::BlockChange;

impl Game {
    /// Right click on a tent or a sleeping bag at `pos`; `false` if it is neither.
    pub(super) fn use_sleeping_spot(&mut self, loader: &ColumnLoader, pos: BlockPos) -> bool {
        let spot = loader.block(pos).and_then(|b| self.rules.sleeping_spot(b));
        if spot.is_none() {
            return false;
        }
        if self.near_sleeping_place(pos) && self.take_action() {
            self.try_sleep(pos);
        }
        true
    }

    /// The sleeping bag at `pos` goes back into the inventory (or to the ground).
    pub(super) fn pack_up(&mut self, loader: &mut ColumnLoader, pos: BlockPos) -> Vec<BlockChange> {
        let Some(block) = loader.block(pos) else {
            return Vec::new();
        };
        let mut changes = Vec::new();
        self.set_block(loader, pos, BlockId::AIR, &mut changes);
        let item = self.rules.block_item(block).filter(|_| !self.is_creative());
        if let Some(item) = item {
            let left = self.give(ItemStack::new(item, 1, &self.rules));
            self.throw_all(left);
        }
        changes
    }
}
