//! Ropes and folding ladders (`Unroll`). A rope put against a wall or under a block
//! unrolls down to the ground or the end of the held stack, one item per length, and
//! breaking a length rolls up everything below it. A folding ladder unfolds up to its
//! length from one item and folds back whole into one item when any length is broken.
//! Either way the items come back where the player broke it, never twice.

use super::Game;
use crate::loader::ColumnLoader;
use strata_core::content::{BlockId, Face, Unroll};
use strata_core::coords::BlockPos;
use strata_core::inventory::ItemStack;
use strata_core::updates::BlockChange;

/// Longest rope unrolled at once (the world's height bounds it anyway).
const MAX_UNROLL: u16 = 512;

impl Game {
    /// Clicking a rope with the same rope: the cell past its far end, if free.
    pub(super) fn rope_end(
        &self,
        loader: &ColumnLoader,
        against: BlockPos,
        block: BlockId,
    ) -> Option<BlockPos> {
        let unroll = self.rules.unrolls(block).filter(|u| u.length.is_none())?;
        if loader.block(against) != Some(block) {
            return None;
        }
        let mut pos = against;
        while loader.block(pos) == Some(block) {
            pos = pos.neighbour(unroll.toward());
        }
        self.unrolls_into(loader, pos, block, unroll).then_some(pos)
    }

    /// A folding ladder never touches another one (each column is one ladder).
    pub(super) fn may_unroll_at(
        &self,
        loader: &ColumnLoader,
        pos: BlockPos,
        block: BlockId,
    ) -> bool {
        let Some(unroll) = self.rules.unrolls(block).filter(|u| u.length.is_some()) else {
            return true;
        };
        loader.block(pos.neighbour(unroll.toward().opposite())) != Some(block)
            && loader.block(pos.neighbour(unroll.toward())) != Some(block)
    }

    /// After the length at `first` is placed: the rest lays itself out beyond it, from
    /// the held stack (a rope) or from the one item (a ladder), until something is in
    /// the way.
    pub(super) fn unroll(
        &mut self,
        loader: &mut ColumnLoader,
        first: BlockPos,
        block: BlockId,
        changes: &mut Vec<BlockChange>,
    ) {
        let Some(unroll) = self.rules.unrolls(block) else {
            return;
        };
        let more = match unroll.length {
            Some(length) => length - 1,
            None => self.rope_left(block),
        };
        let mut pos = first.neighbour(unroll.toward());
        for _ in 0..more.min(MAX_UNROLL) {
            if !self.unrolls_into(loader, pos, block, unroll) {
                break;
            }
            self.set_block(loader, pos, block, changes);
            if unroll.length.is_none() {
                self.consume_held();
            }
            pos = pos.neighbour(unroll.toward());
        }
    }

    /// Lengths of rope still in hand after the first one (as many as the stack in
    /// creative, where nothing is used up).
    fn rope_left(&self, block: BlockId) -> u16 {
        let item = self.rules.block_item(block);
        let held = self.held_stack_count().filter(|_| self.held_item() == item);
        let held = held.unwrap_or(0);
        if self.is_creative() {
            held.saturating_sub(1)
        } else {
            held
        }
    }

    fn unrolls_into(
        &self,
        loader: &ColumnLoader,
        pos: BlockPos,
        block: BlockId,
        unroll: Unroll,
    ) -> bool {
        let next_free = || {
            unroll.length.is_none() || loader.block(pos.neighbour(unroll.toward())) != Some(block)
        };
        pos.is_valid(self.border) && loader.block(pos) == Some(BlockId::AIR) && next_free()
    }

    /// Before the length at `pos` is broken: the lengths that go with it (below it for a
    /// rope, the whole ladder) are removed from the far end in (so none pops off on its
    /// own); returns how many items come back besides the broken length's own loot.
    pub(super) fn roll_up(
        &mut self,
        loader: &mut ColumnLoader,
        pos: BlockPos,
        block: BlockId,
        changes: &mut Vec<BlockChange>,
    ) -> Option<ItemStack> {
        let unroll = self.rules.unrolls(block)?;
        let mut taken = self.lengths_from(loader, pos, block, unroll.toward());
        if unroll.length.is_some() {
            taken.extend(self.lengths_from(loader, pos, block, unroll.toward().opposite()));
        }
        for &length in taken.iter().rev() {
            self.set_block(loader, length, BlockId::AIR, changes);
        }
        let item = self.rules.block_item(block)?;
        let count = match unroll.length {
            Some(_) => 1,
            None => u16::try_from(taken.len()).unwrap_or(u16::MAX),
        };
        (count > 0 && !self.is_creative()).then(|| ItemStack::new(item, count, &self.rules))
    }

    /// The same block's lengths in a row from `pos` (excluded) toward `side`.
    fn lengths_from(
        &self,
        loader: &ColumnLoader,
        pos: BlockPos,
        block: BlockId,
        side: Face,
    ) -> Vec<BlockPos> {
        let mut found = Vec::new();
        let mut at = pos.neighbour(side);
        while loader.block(at) == Some(block) && found.len() < usize::from(MAX_UNROLL) {
            found.push(at);
            at = at.neighbour(side);
        }
        found
    }
}
