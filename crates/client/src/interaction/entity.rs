//! Entities under the crosshair, and the recharge of the next blow at them.

use super::aim::aim_within;
use super::{BlockInfo, Interaction, REPEAT_DELAY};
use crate::camera::Camera;
use crate::hammer::held_gear;
use crate::input::{Action, InputState};
use crate::inventory::ClientInventory;
use crate::world::ClientWorld;
use glam::DVec3;
use strata_core::content::Content;
use strata_core::raycast::{RayHit, ray_box};
use strata_protocol::{NetEntity, WorldAction};

impl Interaction {
    /// Right click gets into the aimed boat or tends the aimed creature, if what is in hand
    /// has anything to do with it; left click strikes, or takes the boat away (creative).
    pub(super) fn entity_action(
        &mut self,
        input: &InputState,
        (world, info): (&ClientWorld, &BlockInfo),
        hotbar: &ClientInventory,
    ) -> Option<WorldAction> {
        let entity = self.entity?;
        let message = if input.just_pressed(Action::Use) && concerns(world, info, entity, hotbar) {
            self.spend_use();
            WorldAction::Interact(entity)
        } else if input.just_pressed(Action::Attack) {
            WorldAction::Attack(entity)
        } else {
            return None;
        };
        self.cooldown = REPEAT_DELAY;
        Some(message)
    }

    /// Who the player looks at within `reach` blocks, farther than the hand goes.
    pub fn far_target(
        &self,
        reach: f64,
        camera: &Camera,
        (world, info): (&ClientWorld, &BlockInfo),
    ) -> Option<NetEntity> {
        let block = aim_within(reach, camera, world, |block| info.hit_box(block));
        // Their own beasts between them and it do not hide it.
        let tame = |id| (world.entities.looks(id)).is_some_and(|looks| looks.tame);
        aim_entity(camera, world, info, (block, reach), |id| {
            Some(id) == self.mount || tame(id)
        })
    }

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

/// Whether a right click with the held item means something to `entity`. To a creature it
/// may not: then the item is used as if nobody was there (one eats before a zombie).
fn concerns(
    world: &ClientWorld,
    info: &BlockInfo,
    entity: NetEntity,
    hotbar: &ClientInventory,
) -> bool {
    let content = &info.content;
    let kind = world.entities.kind(entity);
    let species = kind.and_then(|kind| content.entities.get(kind));
    let mob = species.and_then(|species| species.mob.as_ref());
    let raised = kind.and_then(|kind| content.livestock.get(&kind));
    let looks = world.entities.looks(entity).unwrap_or_default();
    let mounts = species.is_some_and(|species| species.mount.is_some()) && !looks.young;
    let heeds = mounts || looks.tame || looks.leash.is_some();
    let Some(item) = hotbar.selected().filter(|_| mob.is_some()) else {
        // One gets on it, tells one's own to sit or to come, lets go of one on a leash.
        return mob.is_none() || heeds;
    };
    // Whatever is in hand, short of a snack or a bow.
    let bow = content
        .items
        .get(item)
        .is_some_and(|item| item.bow.is_some());
    let handled = heeds && !bow && !content.survival.consumables.contains_key(&item);
    let tended = raised.is_some_and(|raised| {
        let coat = raised.coat.as_ref().is_some_and(|coat| {
            let tool = content.items.get(item).and_then(|item| item.tool.as_ref());
            coat.dyed_by(item).is_some() || tool.is_some_and(|tool| tool.is(&coat.tool))
        });
        // What the player eats too goes to who has a use for it.
        let mine = content.survival.consumables.contains_key(&item);
        let wins = (raised.taming.as_ref()).is_some_and(|taming| taming.eats.contains(&item));
        let eats = wins && !looks.tame || raised.eats.contains(&item);
        let meal = eats && (looks.hungry || !mine);
        let leads = raised.leashable && content.leashes.contains_key(&item);
        coat || meal || leads || raised.milk.is_some_and(|milk| milk.takes == item)
    });
    handled || tended
}

/// The closest entity the view ray crosses within `reach`, if no block is closer.
pub(super) fn aim_entity(
    camera: &Camera,
    world: &ClientWorld,
    info: &BlockInfo,
    (block, reach): (Option<RayHit>, f64),
    skips: impl Fn(NetEntity) -> bool,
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
                    ray_box(origin, direction, min, max, reach)
                })
                .min_by(f64::total_cmp)
        })
        .unwrap_or(reach);
    world
        .entities
        .iter()
        .filter(|(id, _, _)| !skips(*id))
        .filter_map(|(id, kind, pose)| {
            let entity = info.content.entities.get(kind)?;
            if entity.dropped_item.is_some() || entity.xp_orb.is_some() {
                return None;
            }
            let scale = f64::from(world.entities.scale(id));
            let distance = (entity.aimed_boxes(pose.position, pose.yaw, scale))
                .filter_map(|aabb| ray_box(origin, direction, aabb.min, aabb.max, reach))
                .min_by(f64::total_cmp)?;
            (distance < block_distance).then_some((distance, id))
        })
        .min_by(|a, b| a.0.total_cmp(&b.0))
        .map(|(_, id)| id)
}
