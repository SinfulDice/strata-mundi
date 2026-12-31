//! Block clicks shown before the server answers. A predicted cell keeps its predicted
//! block until the server acknowledges the click; meanwhile the server's changes for that
//! cell are kept aside, and the latest one replaces the prediction on acknowledgement.
//! The server stays the only judge: this is only what the client draws.

use crate::interaction::BlockInfo;
use crate::world::ClientWorld;
use std::collections::HashMap;
use strata_core::content::BlockId;
use strata_core::coords::{BlockPos, ColumnPos};
use strata_core::physics::Body;
use strata_core::raycast::RayHit;
use strata_core::updates::{Cell, Laying};
use strata_protocol::{ActionId, MAX_PENDING_ACTIONS, WorldAction};

struct Pending {
    /// The latest click that predicted this cell.
    action: ActionId,
    /// The cell as the server last said it was.
    server: BlockId,
    /// The last input sent before the first click on the cell: replayed inputs up to
    /// this one see the server's block, as the server did when it applied them.
    after_input: u32,
}

#[derive(Default)]
pub struct BlockPredictions {
    last_id: u32,
    /// The server answers in the order of the clicks: this one and all before it.
    last_answered: u32,
    pending: HashMap<BlockPos, Pending>,
}

impl BlockPredictions {
    pub fn next_id(&mut self) -> ActionId {
        self.last_id = self.last_id.wrapping_add(1);
        ActionId(self.last_id)
    }

    /// Whether click `id` may be predicted: past `MAX_PENDING_ACTIONS` clicks without an
    /// answer, the server refuses them, so they are not shown before it answers.
    pub fn may_predict(&self, id: ActionId) -> bool {
        let waiting = id.0.wrapping_sub(self.last_answered);
        waiting as usize <= MAX_PENDING_ACTIONS
    }

    /// Click `action`, sent after input `after_input`, shows a new block at `pos`, which
    /// the server says holds `server`.
    pub fn predict(&mut self, action: ActionId, pos: BlockPos, server: BlockId, after_input: u32) {
        self.pending
            .entry(pos)
            .and_modify(|pending| pending.action = action)
            .or_insert(Pending {
                action,
                server,
                after_input,
            });
    }

    /// The block the server had at `pos` when it applied input `input`, if a click
    /// predicted after that input changed the cell since.
    pub fn block_before(&self, pos: BlockPos, input: u32) -> Option<BlockId> {
        let pending = self.pending.get(&pos)?;
        (input.wrapping_sub(pending.after_input) as i32 <= 0).then_some(pending.server)
    }

    /// The server changed `pos`: `true` to show it now, `false` when a prediction covers
    /// the cell (the change is shown when the click is acknowledged).
    pub fn server_block(&mut self, pos: BlockPos, block: BlockId) -> bool {
        match self.pending.get_mut(&pos) {
            Some(pending) => {
                pending.server = block;
                false
            }
            None => true,
        }
    }

    /// The server finished `action`: the cells it was the last to predict get the
    /// server's block back (a cell predicted again waits for the later answer).
    pub fn acknowledge(&mut self, action: ActionId) -> Vec<(BlockPos, BlockId)> {
        self.last_answered = action.0;
        let mut settled = Vec::new();
        self.pending.retain(|&pos, pending| {
            let done = pending.action == action;
            if done {
                settled.push((pos, pending.server));
            }
            !done
        });
        settled
    }

    /// A column came again (or left): its blocks are the server's, whatever was predicted.
    pub fn forget_column(&mut self, column: ColumnPos) {
        self.pending.retain(|pos, _| pos.column() != column);
    }
}

/// What the client expects the click to change, with the same rules as the server
/// (reach aside); `None` when it expects a refusal or cannot tell.
pub fn predicted_change(
    info: &BlockInfo,
    world: &ClientWorld,
    action: WorldAction,
    player: Option<&Body>,
    yaw: f32,
    creative: bool,
) -> Option<(BlockPos, BlockId)> {
    match action {
        WorldAction::Break { pos } => {
            let current = world.block_at(pos);
            let breakable = creative || info.content.blocks.get(current)?.hardness >= 0.0;
            (world.is_loaded(pos) && current != BlockId::AIR && breakable)
                .then_some((pos, BlockId::AIR))
        }
        WorldAction::Place {
            against,
            face,
            at,
            block,
        } => {
            let hit = RayHit {
                block: against,
                face,
                at,
            };
            predicted_placement(info, world, hit, yaw, block, player)
        }
        WorldAction::Use { .. }
        | WorldAction::StartBreak { .. }
        | WorldAction::StopBreak
        | WorldAction::UseBlock { .. }
        | WorldAction::StartUse { .. }
        | WorldAction::StopUse
        | WorldAction::CancelUse
        | WorldAction::Fill { .. }
        | WorldAction::Drink { .. }
        | WorldAction::Interact(_)
        | WorldAction::Attack(_) => None,
    }
}

pub(crate) fn predicted_placement(
    info: &BlockInfo,
    world: &ClientWorld,
    hit: RayHit,
    yaw: f32,
    block: BlockId,
    player: Option<&Body>,
) -> Option<(BlockPos, BlockId)> {
    let RayHit {
        block: against,
        face,
        ..
    } = hit;
    let blocks = &info.content.blocks;
    let loaded = |pos| world.is_loaded(pos).then(|| world.block_at(pos));
    let free = |pos, block| {
        let shape = info.shape(block);
        !player.is_some_and(|body| body.aabb().overlaps_shape(pos, shape))
    };
    if let Some((pos, double)) = info.updates.completed_slab(block, hit, loaded) {
        return free(pos, double).then_some((pos, double));
    }
    let aimed = world.block_at(against);
    let target = if blocks.get(aimed)?.replaceable {
        against
    } else {
        let target = against.neighbour(face);
        let current = world.block_at(target);
        let taken = info.is_solid(current) || blocks.get(current)?.form.is_some();
        (info.is_solid(aimed) && !taken).then_some(target)?
    };
    let placed = blocks.get(block)?;
    let cell_at = |pos: BlockPos| match world.is_loaded(pos) {
        true => Cell::Block(world.block_at(pos)),
        false => Cell::Unloaded,
    };
    let variant = info
        .updates
        .placed_variant(block, Laying::new(hit, yaw), |side| {
            cell_at(target.neighbour(side))
        });
    let head_room = |variant: BlockId| {
        let half = blocks.get(variant).and_then(|b| b.form?.other_half());
        half.is_none_or(|(side, _)| {
            let above = world.block_at(target.neighbour(side));
            above == BlockId::AIR || blocks.get(above).is_some_and(|b| b.replaceable)
        })
    };
    let allowed = placed.has_item && block != BlockId::AIR && world.is_loaded(target);
    variant
        .filter(|&variant| allowed && free(target, variant) && head_room(variant))
        .map(|variant| (target, variant))
}

#[cfg(test)]
mod tests;
