//! Blocks set by the game, and what every change of blocks brings: items fallen, the other
//! halves of beds, doors and paintings.

use super::Game;
use crate::loader::{Bounded, ColumnLoader};
use crate::systems::wake_boats;
use strata_core::content::BlockId;
use strata_core::coords::BlockPos;
use strata_core::updates::BlockChange;

impl Game {
    pub(super) fn set_block(
        &mut self,
        loader: &mut ColumnLoader,
        pos: BlockPos,
        block: BlockId,
        changes: &mut Vec<BlockChange>,
    ) {
        self.set_blocks(loader, &[(pos, block)], changes);
    }

    /// Sets several blocks at once, before looking at what holds them.
    pub(super) fn set_blocks(
        &mut self,
        loader: &mut ColumnLoader,
        blocks: &[(BlockPos, BlockId)],
        changes: &mut Vec<BlockChange>,
    ) {
        let border = self.border;
        let before = changes.len();
        for &(pos, block) in blocks {
            let mut world = Bounded { loader, border };
            self.updates.set_block(&mut world, pos, block, changes);
        }
        self.settle_blocks(loader, before, changes);
        wake_boats(&mut self.ecs, &self.rules, changes);
        self.settle_block_entities(loader, &changes[before..]);
    }

    /// After the changes written from `from` on.
    pub(super) fn settle_blocks(
        &mut self,
        loader: &mut ColumnLoader,
        from: usize,
        changes: &mut Vec<BlockChange>,
    ) {
        self.settle_falls(loader);
        self.settle_beds(loader, from, changes);
        self.settle_doors(loader, from, changes);
        self.settle_paintings(loader, from, changes);
    }
}
