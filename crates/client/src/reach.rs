//! The reach left by the block about to be placed (structural integrity), looked at
//! again only when the aimed place, the held block or the world changes.

use crate::interaction::BlockInfo;
use crate::prediction::predicted_placement;
use crate::world::ClientWorld;
use strata_core::content::BlockId;
use strata_core::coords::BlockPos;
use strata_core::raycast::RayHit;
use strata_core::structure::{Reach, reach};
use strata_core::updates::BlockAccess;

/// The blocks the client has, for the preview (never written).
struct Seen<'a> {
    world: &'a ClientWorld,
    border: i32,
}

impl BlockAccess for Seen<'_> {
    fn block(&self, pos: BlockPos) -> Option<BlockId> {
        self.world.is_loaded(pos).then(|| self.world.block_at(pos))
    }

    fn set_block(&mut self, _pos: BlockPos, _block: BlockId) -> bool {
        false
    }

    fn contains(&self, pos: BlockPos) -> bool {
        pos.is_valid(self.border)
    }
}

/// What is placed where, against which revision of the world.
type Key = (BlockPos, BlockId, u64);

#[derive(Default)]
pub struct ReachPreview {
    key: Option<Key>,
    reach: Option<Reach>,
}

/// What the preview is asked about.
pub struct Aim<'a> {
    pub world: &'a ClientWorld,
    pub info: &'a BlockInfo,
    pub border: i32,
    pub radius: u16,
    pub target: Option<RayHit>,
    pub held: Option<BlockId>,
    pub yaw: f32,
}

impl ReachPreview {
    pub fn reach(&self) -> Option<Reach> {
        self.reach
    }

    /// Looks again when what would be placed, or the world, changed; `None` when nothing
    /// is about to be placed.
    pub fn refresh(&mut self, aim: Aim<'_>) {
        let placed = aim.target.zip(aim.held).and_then(|(target, block)| {
            predicted_placement(aim.info, aim.world, target, aim.yaw, block, None)
        });
        let Some((pos, block)) = placed else {
            self.key = None;
            self.reach = None;
            return;
        };
        let key = (pos, block, aim.world.revision());
        if self.key == Some(key) {
            return;
        }
        self.key = Some(key);
        let seen = Seen {
            world: aim.world,
            border: aim.border,
        };
        let rules = aim.info.updates.structure();
        self.reach = reach(&seen, rules, pos, block, aim.radius);
    }

    pub fn clear(&mut self) {
        self.key = None;
        self.reach = None;
    }
}
