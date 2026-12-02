//! Aiming, breaking, placing and picking blocks, getting into boats. The client only
//! sends intents; the server decides (block clicks are predicted, see `prediction`).

use crate::camera::Camera;
use crate::hammer::{HeldGear, held_gear, next_area};
use crate::input::{Action, InputState};
use crate::inventory::ClientInventory;
use crate::mining::{Mining, MiningInput};
use crate::world::ClientWorld;
use entity::aim_entity;
use std::sync::Arc;
use strata_core::content::{BlockId, Content, HitBox, ItemAction, ItemId, ItemKind, ToolDef};
use strata_core::physics::LiquidCell;
use strata_core::raycast::{RayHit, raycast};
use strata_core::updates::UpdateRules;
use strata_protocol::{InventoryRequest, NetEntity, WorldAction};

mod entity;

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
    climbable: Vec<bool>,
    sources: Vec<bool>,
    /// Which blocks need support, to predict placements as the server judges them.
    pub updates: UpdateRules,
    /// What adventure mode may break and place.
    adventure: strata_core::content::AdventureRights,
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
        let content_climbable = content.climbable();
        let sources = content
            .blocks
            .iter()
            .map(|(key, _, block)| block.fluid.is_some_and(|state| state.source == key))
            .collect();
        Self {
            updates: UpdateRules::new(&content),
            adventure: strata_core::content::AdventureRights::new(&content),
            content,
            solid,
            hit_boxes,
            items,
            liquids,
            climbable: content_climbable,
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

    pub fn is_climbable(&self, block: BlockId) -> bool {
        self.climbable.get(usize::from(block.0)) == Some(&true)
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
    /// Adventure mode: only the blocks the packs mark are broken or placed.
    pub adventure: bool,
    /// A book in this hotbar slot was right-clicked: its screen opens.
    pub open_book: Option<usize>,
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
        if input.just_pressed(Action::Use)
            && let Some(slot) = crate::instruments::book_in_hand(hotbar, &info.content)
        {
            self.open_book = Some(slot);
            self.cooldown = REPEAT_DELAY;
            return None;
        }
        if input.just_pressed(Action::Use)
            && self.target.is_none()
            && crate::instruments::turn_compass(hotbar, &info.content)
        {
            self.cooldown = REPEAT_DELAY;
            return None;
        }
        let action = held.and_then(|item| info.content.items.get(item)?.action);
        if let (Some(item), Some(action), true) = (held, action, triggered(Action::Use)) {
            let action = use_item(camera, world, info, item, action)
                .filter(|&used| !self.adventure || adventure_may_use(world, info, used));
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
            if self.adventure && !info.adventure.may_place(block) {
                return None;
            }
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
            target: self.target.filter(|hit| {
                let block = world.block_at(hit.block);
                input.is_held(Action::Attack)
                    && (!self.adventure || info.adventure.may_break(block))
            }),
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

    /// Right click on a container or a work station opens it, on a bed, a tent or a
    /// sleeping bag sleeps (sneaking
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
        let bed = info.content.beds.get(id).is_some() || block.sleeping_spot.is_some();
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
            WorldAction::Attack(entity)
        } else {
            return None;
        };
        self.cooldown = REPEAT_DELAY;
        Some(message)
    }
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

/// Adventure mode, as the server judges it: no pouring, taking up or lighting; a hoe or
/// a chisel only works a block that may be broken into one that may be placed.
fn adventure_may_use(world: &ClientWorld, info: &BlockInfo, used: WorldAction) -> bool {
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
