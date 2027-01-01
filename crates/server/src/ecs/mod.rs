//! Home-made ECS: entities are generational handles, each component type lives in its
//! own dense `Storage`, and systems are plain functions that walk those storages.
//! Adding a component = adding a storage field to `Ecs`.

mod entity;
mod mob;
mod projectile;
mod rearing;
mod storage;
mod thoughts;
mod trip;

pub use entity::{Entities, Entity};
pub use mob::{Mob, MoveIntent, Peril, Rider, Shown, Sunburn};
pub use projectile::Projectile;
pub use rearing::Rearing;
pub use storage::Storage;
pub use thoughts::{Doing, Known, Offence, Plan, Search, Sky, Thoughts};
pub use trip::{Aim, Ticket, Travel, Trip};

use crate::game::{CraftWindow, OpenWindow};
use glam::DVec3;
use std::collections::{BTreeSet, VecDeque};
use strata_core::content::{BlockId, EntityTypeId, Face, ItemId, RecipeId};
use strata_core::coords::BlockPos;
use strata_core::experience::Experience;
use strata_core::inventory::{ItemStack, PlayerInventory};
use strata_core::physics::{BoatBody, BoatControls, Body, ItemBody, MoveInput, MovementSettings};
use strata_core::survival::temperature::BodyTemperature;
use strata_core::survival::{Exertion, Health, Needs, StatusEffects};
use strata_core::upgrade::AreaSize;
use strata_protocol::{ActionId, GameMode, WorldAction};

/// Every component storage of the simulation.
#[derive(Debug, Default)]
pub struct Ecs {
    pub entities: Entities,
    pub bodies: Storage<Body>,
    pub controls: Storage<PlayerControl>,
    pub inventories: Storage<PlayerInventory>,
    pub boats: Storage<Boat>,
    /// What each riding player sits in or on.
    pub mounts: Storage<Entity>,
    pub drops: Storage<DroppedItem>,
    /// The container each player has open.
    pub windows: Storage<OpenWindow>,
    /// Each player's crafting grid (2×2, or a crafting table's 3×3).
    pub crafts: Storage<CraftWindow>,
    /// The recipes each player has learnt.
    pub recipes: Storage<BTreeSet<RecipeId>>,
    /// The items each player understands, and the uses counted toward the others.
    pub studies: Storage<strata_core::knowledge::Studies>,
    /// Health of every living body (players, creatures).
    pub healths: Storage<Health>,
    /// Food, thirst, stamina and breath of each player.
    pub needs: Storage<Needs>,
    /// Status effects on living bodies (bleeding, healing, burning).
    pub effects: Storage<StatusEffects>,
    /// Felt temperature and wetness of living bodies.
    pub temperatures: Storage<BodyTemperature>,
    /// The heat last found around a body, while it stays in its cell.
    pub heat_caches: Storage<HeatCache>,
    /// Experience of each player.
    pub experiences: Storage<Experience>,
    /// Experience orbs lying around.
    pub orbs: Storage<XpOrb>,
    /// Training dummies put down.
    pub dummies: Storage<Dummy>,
    /// Living creatures; their body, health and effects are in the storages above.
    pub mobs: Storage<Mob>,
    /// What each creature wants to do, written by its mind and read by the physics.
    pub intents: Storage<MoveIntent>,
    /// Where creatures are going.
    pub trips: Storage<Trip>,
    /// What creatures know and are doing.
    pub thoughts: Storage<Thoughts>,
    pub projectiles: Storage<Projectile>,
}

/// A training dummy: its type, where it stands, the damage of its last hits.
#[derive(Debug, Clone)]
pub struct Dummy {
    pub kind: EntityTypeId,
    pub body: ItemBody,
    pub yaw: f32,
    /// Ticks since it was last hit.
    pub quiet: u32,
    /// Damage dealt since it was last whole.
    pub dealt: f32,
    /// Position last sent to clients.
    pub sent: glam::DVec3,
}

/// An experience orb: its points, falling and flying like an item on the ground.
#[derive(Debug, Clone)]
pub struct XpOrb {
    pub points: u32,
    pub body: ItemBody,
    /// Ticks on the ground.
    pub age: u32,
    /// Ticks left before it can be taken (left by a player who died).
    pub pickup_delay: u32,
    /// Position last sent to clients.
    pub sent: glam::DVec3,
}

/// The strongest heat found from `cell`, until the body leaves it or a block nearby changes.
#[derive(Debug, Clone, Copy)]
pub struct HeatCache {
    pub cell: BlockPos,
    pub warmth: f32,
}

/// Items lying on the ground.
#[derive(Debug, Clone)]
pub struct DroppedItem {
    pub stack: ItemStack,
    pub body: ItemBody,
    /// Ticks on the ground.
    pub age: u32,
    /// Ticks left before it can be picked up (just thrown).
    pub pickup_delay: u32,
    /// Thrown by a player: no creature brings it back to them.
    pub thrown: bool,
    /// Its fall was heard, or never will be.
    pub landed: bool,
    /// Who holds it in its mouth; it goes where they go.
    pub carrier: Option<Entity>,
    /// Position last sent to clients.
    pub sent: glam::DVec3,
}

/// A boat entity: its type, motion, the pilot's last wishes and who sits in it.
#[derive(Debug, Clone)]
pub struct Boat {
    pub kind: EntityTypeId,
    pub body: BoatBody,
    pub controls: BoatControls,
    pub pilot: Option<Entity>,
    /// Position and yaw last sent to clients, to send only changes.
    pub sent: (glam::DVec3, f32),
    /// Ticks spent without a pilot and without moving; past a limit the boat sleeps.
    pub still_ticks: u32,
}

impl Boat {
    pub fn new(kind: EntityTypeId, body: BoatBody) -> Self {
        Self {
            kind,
            body,
            controls: BoatControls::default(),
            pilot: None,
            sent: (body.position, body.yaw),
            still_ticks: 0,
        }
    }
}

/// Inputs received from a player's client, applied one per physics step.
#[derive(Debug, Clone)]
pub struct PlayerControl {
    pub pending: VecDeque<(u32, MoveInput)>,
    pub last_sequence: u32,
    pub movement: MovementSettings,
    pub mode: GameMode,
    /// Inputs that may still be applied: one more per tick, capped, so a client can catch
    /// up after a stall but never move faster than the clock on average.
    pub input_budget: u8,
    /// Ticks without any input; past a limit the body moves on its own (it falls).
    pub idle_ticks: u32,
    /// Where the player looks (yaw, pitch), from the last input.
    pub look: [f32; 2],
    /// Tick of the last block broken or placed (rate limit).
    pub last_action: Option<u64>,
    /// Clicks that came too soon after the last action, answered in their order.
    pub actions: VecDeque<Queued>,
    /// Sneak was held in the last input: getting off a boat needs a new press.
    pub sneaking: bool,
    /// The block being broken in survival.
    pub mining: Option<Mining>,
    /// Effort since the needs last counted it (sprint, jumps, blocks broken).
    pub exertion: Exertion,
    /// Blocks fallen at the last landing since the gauges last counted (fall damage).
    pub fallen: f64,
    /// The item being eaten, drunk or applied, held down since `started`.
    pub using: Option<Using>,
    /// Tick of the last blow (the next one charges from there).
    pub last_attack: Option<u64>,
    /// In bed: the bed's foot and the ticks slept.
    pub sleeping: Option<(BlockPos, u16)>,
    /// Sitting on a chair.
    pub seat: Option<Seat>,
    /// The sign the server let them write on, until they do.
    pub writing: Option<Writing>,
}

/// A sign opened for a player to write on.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Writing {
    pub sign: BlockPos,
    /// They just put it down: theirs to write whatever they may break.
    pub new: bool,
}

/// Where a player sits.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Seat {
    pub chair: BlockPos,
    /// Where they stood before: where they get up, and what a save keeps.
    pub from: DVec3,
    /// Asked to get up (jump, or a new sneak press).
    pub leaving: bool,
}

/// An item held down with the use button (`StartUse`), consumed once `needed` ticks pass.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Using {
    pub item: ItemId,
    pub slot: usize,
    pub started: u64,
    pub needed: u16,
}

/// A survival break in progress, from `StartBreak`.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Mining {
    pub pos: BlockPos,
    /// The block hit: another one there ends the break.
    pub block: BlockId,
    /// The held item: changing it ends the break.
    pub item: Option<ItemId>,
    pub started: u64,
    /// Ticks the block takes with that item.
    pub needed: u32,
    /// Crack stage last reported.
    pub stage: Option<usize>,
    /// How the block was hit, for a hammer's area.
    pub swing: Swing,
}

/// Where and how a hit lands: the face, the hammer area chosen, the player's facing.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Swing {
    pub face: Face,
    pub area: AreaSize,
    pub yaw: f32,
}

/// A click waiting for its turn.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Queued {
    pub id: ActionId,
    pub action: WorldAction,
    /// Too many clicks wait already: refused, but answered in its turn.
    pub refused: bool,
    /// The last input received before the click: the client predicted the click after
    /// that input, so the server runs it after that input too.
    pub after_input: Option<u32>,
}

impl Queued {
    /// Whether the inputs received before the click have all been applied.
    pub fn inputs_done(&self, last_applied: u32) -> bool {
        self.after_input
            .is_none_or(|after| after.wrapping_sub(last_applied) as i32 <= 0)
    }
}

impl PlayerControl {
    pub fn new(movement: MovementSettings, mode: GameMode) -> Self {
        Self {
            pending: VecDeque::new(),
            last_sequence: 0,
            movement,
            mode,
            input_budget: 0,
            idle_ticks: 0,
            look: [0.0; 2],
            seat: None,
            writing: None,
            last_action: None,
            actions: VecDeque::new(),
            sneaking: false,
            mining: None,
            exertion: Exertion::default(),
            fallen: 0.0,
            using: None,
            last_attack: None,
            sleeping: None,
        }
    }
}

impl Ecs {
    pub fn despawn(&mut self, entity: Entity) {
        self.bodies.remove(entity);
        self.controls.remove(entity);
        self.inventories.remove(entity);
        self.boats.remove(entity);
        self.mounts.remove(entity);
        self.drops.remove(entity);
        self.windows.remove(entity);
        self.crafts.remove(entity);
        self.recipes.remove(entity);
        self.studies.remove(entity);
        self.healths.remove(entity);
        self.needs.remove(entity);
        self.effects.remove(entity);
        self.temperatures.remove(entity);
        self.heat_caches.remove(entity);
        self.experiences.remove(entity);
        self.orbs.remove(entity);
        self.dummies.remove(entity);
        self.mobs.remove(entity);
        self.intents.remove(entity);
        self.trips.remove(entity);
        self.thoughts.remove(entity);
        self.projectiles.remove(entity);
        self.entities.despawn(entity);
    }
}
