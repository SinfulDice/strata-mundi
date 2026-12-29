//! Aiming, breaking, placing and picking blocks, using entities. The client only
//! sends intents; the server decides (block clicks are predicted, see `prediction`).

use crate::camera::Camera;
use crate::hammer::{HeldGear, held_gear, next_area};
use crate::input::{Action, InputState};
use crate::inventory::ClientInventory;
use crate::mining::{Mining, MiningInput};
use crate::world::ClientWorld;
use entity::aim_entity;
use strata_core::content::{BlockId, ItemId};
use strata_core::raycast::RayHit;
use strata_protocol::{InventoryRequest, NetEntity, WorldAction};

mod aim;
mod block_info;
mod entity;
#[cfg(test)]
#[allow(clippy::unwrap_used)]
mod usable_tests;

pub(crate) use aim::aim_source;
use aim::{adventure_may_use, aim, use_item};
pub use block_info::BlockInfo;

/// Creative reach, in blocks from the eyes.
const REACH: f64 = 5.0;
/// Holding a button repeats the action this often (seconds), like Minecraft.
const REPEAT_DELAY: f32 = 0.25;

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
    /// What the player rides: never aimed at.
    pub mount: Option<NetEntity>,
    /// Survival breaking in progress, and the cracks to draw.
    pub mining: Mining,
    cooldown: f32,
    /// The use button did something that is not repeated (a door opened, a seat taken):
    /// held down, it does nothing more until it is let go.
    use_spent: bool,
    /// Seconds since the last blow, and the hotbar slot it was given with (another slot
    /// starts the recharge over, as the server counts it from the last blow).
    since_blow: f32,
    blow_slot: usize,
    /// Adventure mode: only the blocks the packs mark are broken or placed.
    pub adventure: bool,
    /// A book in this hotbar slot was right-clicked: its screen opens.
    pub open_book: Option<usize>,
    /// The whistle in hand was blown: the companions are called.
    pub whistled: Option<ItemId>,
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
        self.entity = aim_entity(camera, world, info, (self.target, REACH), |id| {
            Some(id) == self.mount
        });
        if self.entity.is_some() {
            self.target = None;
        }
        self.cooldown = (self.cooldown - dt).max(0.0);
        self.since_blow += dt;
        if hotbar.selected_index() != self.blow_slot {
            self.blow_slot = hotbar.selected_index();
            self.since_blow = 0.0;
        }
        if !input.is_held(Action::Use) || input.just_pressed(Action::Use) {
            self.use_spent = false;
        }
        if let Some(message) = self.entity_action(input, (world, info), hotbar) {
            return Some(message);
        }
        if let Some(open) = self.container_action(world, info, input, hotbar.selected()) {
            return Some(open);
        }
        let (cooldown, use_spent) = (self.cooldown, self.use_spent);
        let triggered = |action| {
            let repeats = cooldown == 0.0 && !(action == Action::Use && use_spent);
            input.just_pressed(action) || (input.is_held(action) && repeats)
        };
        let held = hotbar.selected();
        if input.just_pressed(Action::Use)
            && let Some(bag) = held.and_then(|item| info.content.bags.get(item))
        {
            self.spend_use();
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
            self.spend_use();
            return None;
        }
        if input.just_pressed(Action::Use)
            && !aims_usable
            && (crate::instruments::read_page(hotbar, &info.content)
                || crate::instruments::read_note(hotbar, &info.content))
        {
            self.spend_use();
            return None;
        }
        if input.just_pressed(Action::Use)
            && !aims_usable
            && let Some(whistle) = crate::instruments::whistle_in_hand(hotbar, &info.content)
        {
            self.whistled = Some(whistle);
            self.spend_use();
            return None;
        }
        if input.just_pressed(Action::Use)
            && self.target.is_none()
            && crate::instruments::turn_compass(hotbar, &info.content)
        {
            self.spend_use();
            return None;
        }
        let action = held.and_then(|item| info.content.items.get(item)?.action);
        let uses = triggered(Action::Use) && self.entity.is_none();
        if let (Some(item), Some(action), true) = (held, action, uses) {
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
    fn spend_use(&mut self) {
        self.cooldown = REPEAT_DELAY;
        self.use_spent = true;
    }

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

    /// Right click uses the aimed block: opens a container, a station or a door, sleeps in
    /// a bed, sits on a chair… (sneaking places against it instead).
    fn container_action(
        &mut self,
        world: &ClientWorld,
        info: &BlockInfo,
        input: &InputState,
        held: Option<ItemId>,
    ) -> Option<WorldAction> {
        let target = self.target?;
        let id = world.block_at(target.block);
        let usable = info.is_usable(id)
            || info.grills(id, held)
            || (world.entities).serves_as_post(target.block, id, &info.content);
        let opens = usable && input.just_pressed(Action::Use) && !input.is_held(Action::Sneak);
        if !opens {
            return None;
        }
        self.spend_use();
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
}
