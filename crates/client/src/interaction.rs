//! Aiming, breaking, placing and picking blocks, getting into boats. The client only
//! sends intents; the server decides (block clicks are predicted, see `prediction`).

use crate::camera::Camera;
use crate::hammer::{HeldGear, held_gear, next_area};
use crate::input::{Action, InputState};
use crate::inventory::ClientInventory;
use crate::mining::{Mining, MiningInput};
use crate::world::ClientWorld;
use glam::DVec3;
use std::sync::Arc;
use strata_core::content::{BlockId, Content, HitBox, ItemAction, ItemId, ItemKind, ToolDef};
use strata_core::physics::{Aabb, LiquidCell};
use strata_core::raycast::{RayHit, ray_box, raycast};
use strata_core::updates::UpdateRules;
use strata_protocol::{InventoryRequest, NetEntity, WorldAction};

/// Creative reach, in blocks from the eyes.
const REACH: f64 = 5.0;
/// Holding a button repeats the action this often (seconds), like Minecraft.
const REPEAT_DELAY: f32 = 0.25;

/// Block lookups the interaction code needs, built once from the content.
pub struct BlockInfo {
    pub content: Arc<Content>,
    solid: Vec<bool>,
    hit_boxes: Vec<Option<HitBox>>,
    items: Vec<Option<ItemId>>,
    liquids: Vec<Option<LiquidCell>>,
    sources: Vec<bool>,
    /// Which blocks need support, to predict placements as the server judges them.
    pub updates: UpdateRules,
}

impl BlockInfo {
    pub fn new(content: Arc<Content>) -> Self {
        let solid = content.solidity();
        let hit_boxes = content
            .blocks
            .iter()
            .map(|(_, _, block)| block.hit_box())
            .collect();
        let items = content
            .blocks
            .iter()
            .map(|(key, _, _)| content.block_name(key).and_then(|id| content.items.key(id)))
            .collect();
        let liquids = content.liquids();
        let sources = content
            .blocks
            .iter()
            .map(|(key, _, block)| block.fluid.is_some_and(|state| state.source == key))
            .collect();
        Self {
            updates: UpdateRules::new(&content),
            content,
            solid,
            hit_boxes,
            items,
            liquids,
            sources,
        }
    }

    pub fn is_solid(&self, block: BlockId) -> bool {
        self.solid
            .get(usize::from(block.0))
            .copied()
            .unwrap_or(false)
    }

    pub fn hit_box(&self, block: BlockId) -> Option<HitBox> {
        self.hit_boxes.get(usize::from(block.0)).copied().flatten()
    }

    pub fn liquid(&self, block: BlockId) -> Option<LiquidCell> {
        self.liquids.get(usize::from(block.0)).copied().flatten()
    }

    /// What an empty bucket can aim at: a liquid source counts as a full block.
    fn bucket_hit_box(&self, block: BlockId) -> Option<HitBox> {
        let source = self.sources.get(usize::from(block.0)) == Some(&true);
        if source {
            Some(HitBox::FULL)
        } else {
            self.hit_box(block)
        }
    }

    /// Boats go on liquids too: any liquid counts as a full block.
    fn boat_hit_box(&self, block: BlockId) -> Option<HitBox> {
        match self.liquid(block) {
            Some(_) => Some(HitBox::FULL),
            None => self.hit_box(block),
        }
    }

    pub fn item_of(&self, block: BlockId) -> Option<ItemId> {
        self.items.get(usize::from(block.0)).copied().flatten()
    }

    /// Ticks of hitting that break `block` with the `held` tool (`None`: never).
    pub fn break_ticks(&self, block: BlockId, held: Option<&ToolDef>) -> Option<u32> {
        self.content.blocks.get(block)?.break_ticks(held)
    }

    pub fn block_of(&self, item: ItemId) -> Option<BlockId> {
        match self.content.items.get(item)?.kind {
            ItemKind::Block(block) => Some(block),
            ItemKind::Flat(_) => None,
        }
    }
}

/// The stack in hand as breaking needs it.
#[derive(Clone, Copy)]
struct Swing<'a> {
    held: Option<ItemId>,
    gear: &'a HeldGear,
    yaw: f32,
}

#[derive(Default)]
pub struct Interaction {
    pub target: Option<RayHit>,
    /// Entity aimed at, closer than any block.
    pub entity: Option<NetEntity>,
    /// The boat the player sits in: never aimed at.
    pub mount: Option<NetEntity>,
    /// Survival breaking in progress, and the cracks to draw.
    pub mining: Mining,
    cooldown: f32,
    /// Seconds since the last blow, and the hotbar slot it was given with (another slot
    /// starts the recharge over, as the server counts it from the last blow).
    since_blow: f32,
    blow_slot: usize,
}

impl Interaction {
    pub fn update(
        &mut self,
        dt: f32,
        camera: &Camera,
        world: &ClientWorld,
        info: &BlockInfo,
        input: &InputState,
        hotbar: &mut ClientInventory,
    ) -> Option<WorldAction> {
        self.target = aim(camera, world, |block| info.hit_box(block));
        self.entity = aim_entity(camera, world, info, self.target, self.mount);
        if self.entity.is_some() {
            self.target = None;
        }
        self.cooldown = (self.cooldown - dt).max(0.0);
        self.since_blow += dt;
        if hotbar.selected_index() != self.blow_slot {
            self.blow_slot = hotbar.selected_index();
            self.since_blow = 0.0;
        }
        if let Some(message) = self.entity_action(input) {
            return Some(message);
        }
        if let Some(open) = self.container_action(world, info, input) {
            return Some(open);
        }
        let cooldown = self.cooldown;
        let triggered =
            |action| input.just_pressed(action) || (input.is_held(action) && cooldown == 0.0);
        let held = hotbar.selected();
        if input.just_pressed(Action::Use)
            && let Some(bag) = held.and_then(|item| info.content.bags.get(item))
        {
            self.cooldown = REPEAT_DELAY;
            return self.use_bag(bag.placed, input, hotbar);
        }
        let action = held.and_then(|item| info.content.items.get(item)?.action);
        if let (Some(item), Some(action), true) = (held, action, triggered(Action::Use)) {
            let action = use_item(camera, world, info, item, action);
            if action.is_some() {
                self.cooldown = REPEAT_DELAY;
            }
            return action;
        }
        if input.just_pressed(Action::HammerArea)
            && let Some(request) = next_area(hotbar, &info.content)
        {
            hotbar.request(request);
        }
        let gear = held_gear(hotbar, &info.content);
        let creative = hotbar.creative;
        let swing = Swing {
            held,
            gear: &gear,
            yaw: camera.yaw,
        };
        if let Some(action) = self.mine(dt, (world, info), input, swing, creative) {
            return Some(action);
        }
        let target = self.target?;
        if input.just_pressed(Action::PickBlock) {
            if let Some(item) = info.item_of(world.block_at(target.block)) {
                hotbar.pick(item, &info.content.items);
            }
            return None;
        }
        let action = if hotbar.creative && triggered(Action::Attack) {
            Some(WorldAction::Break { pos: target.block })
        } else if triggered(Action::Use) {
            let block = hotbar.selected().and_then(|item| info.block_of(item))?;
            Some(WorldAction::Place {
                against: target.block,
                face: target.face,
                block,
            })
        } else {
            None
        };
        if action.is_some() {
            self.cooldown = REPEAT_DELAY;
        }
        action
    }
}

impl Interaction {
    /// Survival: holding the attack button on a block breaks it over time; creative
    /// breaks on click (in `update`).
    fn mine(
        &mut self,
        dt: f32,
        (world, info): (&ClientWorld, &BlockInfo),
        input: &InputState,
        swing: Swing<'_>,
        creative: bool,
    ) -> Option<WorldAction> {
        if creative {
            return self.mining.cancel();
        }
        let mining = MiningInput {
            world,
            info,
            target: self.target.filter(|_| input.is_held(Action::Attack)),
            held: swing.held,
            gear: swing.gear,
            yaw: swing.yaw,
            ready: self.cooldown == 0.0,
        };
        let action = self.mining.update(dt, &mining);
        if matches!(action, Some(WorldAction::Break { .. })) {
            self.cooldown = REPEAT_DELAY;
        }
        action
    }

    /// Right click on a container or a work station opens it, on a bed sleeps (sneaking
    /// places against it instead).
    fn container_action(
        &mut self,
        world: &ClientWorld,
        info: &BlockInfo,
        input: &InputState,
    ) -> Option<WorldAction> {
        let target = self.target?;
        let id = world.block_at(target.block);
        let block = info.content.blocks.get(id)?;
        let bed = info.content.beds.get(id).is_some();
        let opens = (block.container.is_some()
            || block.station.is_some()
            || block.furnace.is_some()
            || bed)
            && input.just_pressed(Action::Use)
            && !input.is_held(Action::Sneak);
        if !opens {
            return None;
        }
        self.cooldown = REPEAT_DELAY;
        Some(WorldAction::UseBlock { pos: target.block })
    }

    /// Right click with a bag in hand opens it; sneaking, it is put down against the
    /// aimed block (if it can be).
    fn use_bag(
        &self,
        placed: Option<BlockId>,
        input: &InputState,
        hotbar: &mut ClientInventory,
    ) -> Option<WorldAction> {
        if !input.is_held(Action::Sneak) {
            let slot = u16::try_from(hotbar.selected_index()).unwrap_or(0);
            hotbar.request(InventoryRequest::OpenBag(slot));
            return None;
        }
        let target = self.target?;
        Some(WorldAction::Place {
            against: target.block,
            face: target.face,
            block: placed?,
        })
    }

    /// Right click gets into the aimed boat, left click takes it away (creative).
    fn entity_action(&mut self, input: &InputState) -> Option<WorldAction> {
        let entity = self.entity?;
        let message = if input.just_pressed(Action::Use) {
            WorldAction::Interact(entity)
        } else if input.just_pressed(Action::Attack) {
            self.since_blow = 0.0;
            WorldAction::Attack(entity)
        } else {
            return None;
        };
        self.cooldown = REPEAT_DELAY;
        Some(message)
    }
}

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
}

/// The closest entity the view ray crosses within reach, if no block is closer.
fn aim_entity(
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
            let (min, max) = (
                corner + DVec3::from(shape.min),
                corner + DVec3::from(shape.max),
            );
            ray_box(origin, direction, min, max, REACH)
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
            let size = entity.size;
            let aabb = Aabb::standing(pose.position, size.width, size.height);
            let distance = ray_box(origin, direction, aabb.min, aabb.max, REACH)?;
            (distance < block_distance).then_some((distance, id))
        })
        .min_by(|a, b| a.0.total_cmp(&b.0))
        .map(|(_, id)| id)
}

/// Buckets: a full one pours against what is aimed at, an empty one takes the source;
/// flint and steel lights the aimed face; boats go on the aimed liquid or block; hoes
/// and chisels work the aimed block.
fn use_item(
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

fn aim(
    camera: &Camera,
    world: &ClientWorld,
    hit_box: impl Fn(BlockId) -> Option<HitBox>,
) -> Option<RayHit> {
    let direction = camera.forward().as_dvec3();
    raycast(camera.position, direction, REACH, |pos| {
        hit_box(world.block_at(pos))
    })
}
