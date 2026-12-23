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
use strata_core::content::{BlockId, Content, HitShape, ItemId, ItemKind, ToolDef};
use strata_core::physics::LiquidCell;
use strata_core::raycast::RayHit;
use strata_core::shape::Shape;
use strata_core::updates::UpdateRules;
use strata_protocol::{InventoryRequest, NetEntity, WorldAction};

mod aim;
mod entity;
#[cfg(test)]
#[allow(clippy::unwrap_used)]
mod usable_tests;

pub(crate) use aim::aim_source;
use aim::{adventure_may_use, aim, use_item};

/// Creative reach, in blocks from the eyes.
const REACH: f64 = 5.0;
/// Holding a button repeats the action this often (seconds), like Minecraft.
const REPEAT_DELAY: f32 = 0.25;

/// Block lookups the interaction code needs, built once from the content.
pub struct BlockInfo {
    pub content: Arc<Content>,
    /// What each block stops bodies with.
    shapes: Vec<Shape>,
    hit_boxes: Vec<Option<HitShape>>,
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
        let shapes = content.barriers();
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
            shapes,
            hit_boxes,
            items,
            liquids,
            climbable: content_climbable,
            sources,
        }
    }

    pub fn is_solid(&self, block: BlockId) -> bool {
        !self.shape(block).is_empty()
    }

    /// What the block stops bodies with.
    pub fn shape(&self, block: BlockId) -> Shape {
        (self.shapes.get(usize::from(block.0)))
            .copied()
            .unwrap_or(Shape::Empty)
    }

    pub fn hit_box(&self, block: BlockId) -> Option<HitShape> {
        self.hit_boxes.get(usize::from(block.0)).copied().flatten()
    }

    pub fn is_climbable(&self, block: BlockId) -> bool {
        self.climbable.get(usize::from(block.0)) == Some(&true)
    }

    /// Containers, work stations, furnaces, places to sleep, doors, chairs, signs… : right
    /// click uses them.
    pub fn is_usable(&self, block: BlockId) -> bool {
        let bed = self.content.beds.get(block).is_some();
        self.content.blocks.get(block).is_some_and(|def| {
            bed || def.sleeping_spot.is_some()
                || def.container.is_some()
                || def.station.is_some()
                || def.furnace.is_some()
                || def.form.is_some_and(|form| form.kind.is_used())
        })
    }

    /// Whether `block` is a grill that cooks `held` (laid on it with a right click).
    pub fn grills(&self, block: BlockId, held: Option<ItemId>) -> bool {
        let cooking = &self.content.cooking;
        let grill = cooking.grill(block);
        held.zip(grill)
            .is_some_and(|(item, grill)| cooking.grilled(grill, item).is_some())
    }

    pub fn liquid(&self, block: BlockId) -> Option<LiquidCell> {
        self.liquids.get(usize::from(block.0)).copied().flatten()
    }

    /// What an empty bucket can aim at: a liquid source counts as a full block.
    fn bucket_hit_box(&self, block: BlockId) -> Option<HitShape> {
        let source = self.sources.get(usize::from(block.0)) == Some(&true);
        if source {
            Some(HitShape::FULL)
        } else {
            self.hit_box(block)
        }
    }

    /// Boats go on liquids too: any liquid counts as a full block.
    fn boat_hit_box(&self, block: BlockId) -> Option<HitShape> {
        match self.liquid(block) {
            Some(_) => Some(HitShape::FULL),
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
        if let Some(open) = self.container_action(world, info, input, hotbar.selected()) {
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
        let aims_usable = self
            .target
            .is_some_and(|hit| info.is_usable(world.block_at(hit.block)));
        if input.just_pressed(Action::Use)
            && !aims_usable
            && let Some(slot) = crate::instruments::book_in_hand(hotbar, &info.content)
        {
            self.open_book = Some(slot);
            self.cooldown = REPEAT_DELAY;
            return None;
        }
        if input.just_pressed(Action::Use)
            && !aims_usable
            && (crate::instruments::read_page(hotbar, &info.content)
                || crate::instruments::read_note(hotbar, &info.content))
        {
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
        } else if triggered(Action::Use) && (!aims_usable || input.is_held(Action::Sneak)) {
            let block = hotbar.selected().and_then(|item| info.block_of(item))?;
            if self.adventure && !info.adventure.may_place(block) {
                return None;
            }
            Some(WorldAction::Place {
                against: target.block,
                face: target.face,
                at: target.at,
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
        held: Option<ItemId>,
    ) -> Option<WorldAction> {
        let target = self.target?;
        let id = world.block_at(target.block);
        let usable = info.is_usable(id) || info.grills(id, held);
        let opens = usable && input.just_pressed(Action::Use) && !input.is_held(Action::Sneak);
        if !opens {
            return None;
        }
        self.cooldown = REPEAT_DELAY;
        Some(WorldAction::UseBlock {
            pos: target.block,
            at: target.at,
        })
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
            at: target.at,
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
