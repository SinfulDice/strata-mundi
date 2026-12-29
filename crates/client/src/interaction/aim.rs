use super::{BlockInfo, REACH};
use crate::camera::Camera;
use crate::world::ClientWorld;
use strata_core::content::{BlockId, HitShape, ItemAction, ItemId};
use strata_core::raycast::{RayHit, raycast};
use strata_protocol::WorldAction;

/// Buckets: a full one pours against what is aimed at, an empty one takes the source;
/// flint and steel lights the aimed face; boats go on the aimed liquid or block; hoes
/// and chisels work the aimed block.
pub(super) fn use_item(
    camera: &Camera,
    world: &ClientWorld,
    info: &BlockInfo,
    item: ItemId,
    action: ItemAction,
) -> Option<WorldAction> {
    let target = match action {
        ItemAction::PlaceFluid(_) | ItemAction::Ignite(_) | ItemAction::Work => {
            aim(camera, world, |block| info.hit_box(block))
        }
        ItemAction::TakeFluid => aim(camera, world, |block| info.bucket_hit_box(block)),
        ItemAction::PlaceEntity(_) => aim(camera, world, |block| info.boat_hit_box(block)),
    }?;
    Some(WorldAction::Use {
        item,
        against: target.block,
        face: target.face,
    })
}

/// The liquid source (or block) aimed at, as an empty bucket or bottle sees it.
pub(crate) fn aim_source(camera: &Camera, world: &ClientWorld, info: &BlockInfo) -> Option<RayHit> {
    aim(camera, world, |block| info.bucket_hit_box(block))
}

pub(super) fn aim(
    camera: &Camera,
    world: &ClientWorld,
    hit_box: impl Fn(BlockId) -> Option<HitShape>,
) -> Option<RayHit> {
    aim_within(REACH, camera, world, hit_box)
}

pub(super) fn aim_within(
    reach: f64,
    camera: &Camera,
    world: &ClientWorld,
    hit_box: impl Fn(BlockId) -> Option<HitShape>,
) -> Option<RayHit> {
    let direction = camera.forward().as_dvec3();
    raycast(camera.position, direction, reach, |pos| {
        hit_box(world.block_at(pos))
    })
}

/// Adventure mode, as the server judges it: no pouring, taking up or lighting; a hoe or
/// a chisel only works a block that may be broken into one that may be placed.
pub(super) fn adventure_may_use(world: &ClientWorld, info: &BlockInfo, used: WorldAction) -> bool {
    let WorldAction::Use { item, against, .. } = used else {
        return true;
    };
    match info.content.items.get(item).and_then(|entry| entry.action) {
        Some(ItemAction::PlaceFluid(_) | ItemAction::TakeFluid | ItemAction::Ignite(_)) => false,
        Some(ItemAction::Work) => {
            let block = world.block_at(against);
            let tool = info.content.items.get(item).and_then(|e| e.tool.as_ref());
            let worked =
                tool.and_then(|tool| info.content.blocks.get(block)?.worked_by(&tool.kinds));
            worked.is_some_and(|w| {
                info.adventure.may_break(block) && info.adventure.may_place(w.into)
            })
        }
        _ => true,
    }
}
