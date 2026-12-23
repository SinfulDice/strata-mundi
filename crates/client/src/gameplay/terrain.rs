//! The world as movement sees it, on the client.

use crate::interaction::BlockInfo;
use crate::streaming::WorldView;
use strata_core::coords::BlockPos;
use strata_core::physics::{Terrain, TerrainFns, shape_at};

/// The same solidity and liquid rules as the server (`shape_at`), on the client's copy
/// of the world; with `before: Some(input)`, as the server had it when it applied that
/// input (the cells predicted by later clicks keep the server's block).
pub(super) fn terrain<'a>(
    view: &'a WorldView,
    info: &'a BlockInfo,
    border: i32,
    before: Option<u32>,
) -> impl Terrain + 'a {
    let block = move |pos| {
        before
            .and_then(|input| view.predictions.block_before(pos, input))
            .unwrap_or_else(|| view.world.block_at(pos))
    };
    TerrainFns {
        solid: move |x, y, z| {
            shape_at(BlockPos::new(x, y, z), border, |pos| {
                view.world.is_loaded(pos).then(|| info.shape(block(pos)))
            })
        },
        liquid: move |x, y, z| info.liquid(block(BlockPos::new(x, y, z))),
        climbable: move |x, y, z| info.is_climbable(block(BlockPos::new(x, y, z))),
    }
}
