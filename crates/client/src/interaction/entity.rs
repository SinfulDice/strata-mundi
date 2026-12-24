//! Entities under the crosshair, and the recharge of the next blow at them.

use super::{BlockInfo, Interaction, REACH};
use crate::camera::Camera;
use crate::hammer::held_gear;
use crate::inventory::ClientInventory;
use crate::world::ClientWorld;
use glam::DVec3;
use strata_core::content::Content;
use strata_core::physics::Aabb;
use strata_core::raycast::{RayHit, ray_box};
use strata_protocol::NetEntity;

impl Interaction {
    /// How charged the next blow is, 0 to 1, with the held weapon (or a fist).
    pub fn blow_charge(&self, hotbar: &ClientInventory, content: &Content) -> f32 {
        let combat = &content.survival.rules.combat;
        let speed = held_gear(hotbar, content)
            .weapon()
            .map_or(combat.fist_speed, |weapon| weapon.attack_speed);
        let ticks = (self.since_blow * 20.0) as u64;
        strata_core::survival::charge(ticks, speed)
    }

    /// A blow landed: the server counts the next recharge from now.
    pub fn blow_landed(&mut self) {
        self.since_blow = 0.0;
    }
}

/// The closest entity the view ray crosses within reach, if no block is closer.
pub(super) fn aim_entity(
    camera: &Camera,
    world: &ClientWorld,
    info: &BlockInfo,
    block: Option<RayHit>,
    mount: Option<NetEntity>,
) -> Option<NetEntity> {
    let direction = camera.forward().as_dvec3().try_normalize()?;
    let origin = camera.position;
    let block_distance = block
        .and_then(|hit| {
            let shape = info.hit_box(world.block_at(hit.block))?;
            let corner = DVec3::new(
                f64::from(hit.block.x),
                f64::from(hit.block.y),
                f64::from(hit.block.z),
            );
            (shape.boxes())
                .filter_map(|hit_box| {
                    let min = corner + DVec3::from(hit_box.min);
                    let max = corner + DVec3::from(hit_box.max);
                    ray_box(origin, direction, min, max, REACH)
                })
                .min_by(f64::total_cmp)
        })
        .unwrap_or(REACH);
    world
        .entities
        .iter()
        .filter(|(id, _, _)| Some(*id) != mount)
        .filter_map(|(id, kind, pose)| {
            let entity = info.content.entities.get(kind)?;
            if entity.dropped_item.is_some() || entity.xp_orb.is_some() {
                return None;
            }
            let (size, scale) = (entity.size, f64::from(world.entities.scale(id)));
            let (width, height) = (size.width * scale, size.height * scale);
            let aabb = Aabb::standing(pose.position, width, height);
            let distance = ray_box(origin, direction, aabb.min, aabb.max, REACH)?;
            (distance < block_distance).then_some((distance, id))
        })
        .min_by(|a, b| a.0.total_cmp(&b.0))
        .map(|(_, id)| id)
}
