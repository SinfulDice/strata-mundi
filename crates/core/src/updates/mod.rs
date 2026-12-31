//! Block updates: when a block changes, its six neighbours react (unsupported plants
//! drop, liquids wake up). Liquids then flow from a queue of active blocks planned for a
//! given tick: the world is never scanned, and still water stays still until disturbed.
//! Fires share the queue and its budget (one fire step weighs three liquid steps): they
//! age, spread and burn out.

mod fire;
#[cfg(test)]
mod fire_tests;
#[cfg(test)]
mod flow_tests;
mod fluid;
mod forms;
#[cfg(test)]
mod forms_tests;
#[cfg(test)]
mod hardening_tests;
#[cfg(test)]
mod joinery_tests;
mod rules;
#[cfg(test)]
mod support_tests;
#[cfg(test)]
mod tests;

pub use fire::FireSettings;
pub use forms::Laying;
pub use rules::{Cell, UpdateRules};

use crate::content::{BlockId, Face};
use crate::coords::BlockPos;
use crate::dimension::DimensionId;
use crate::structure::{self, Integrity, StructureSettings};
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, HashMap};
use std::sync::Arc;

pub type BlockChange = (BlockPos, BlockId);

/// Ticks before a liquid waiting for an unloaded neighbour tries again.
const WAIT_TICKS: u64 = 20;
/// A fire step reads its whole box of air: measured at about three liquid steps
/// (`fire/prairie_fire_40_ticks` against `fluids/large_flow_settles`), so it counts as
/// three in the budget.
const FIRE_UPDATE_COST: u32 = 3;

/// The blocks a simulation reads and writes (the loaded columns, on the server).
pub trait BlockAccess {
    /// `None` when the block's column is not loaded.
    fn block(&self, pos: BlockPos) -> Option<BlockId>;
    /// `false` when the block's column is not loaded.
    fn set_block(&mut self, pos: BlockPos, block: BlockId) -> bool;
    /// Inside the world (height and border).
    fn contains(&self, pos: BlockPos) -> bool {
        pos.is_in_height_range()
    }
    /// Rain falls on this block and puts out fire there. No weather before v0.5.
    fn rains_on(&self, _pos: BlockPos) -> bool {
        false
    }
}

/// World option: liquids may be frozen, and their cost per tick is bounded.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct FluidSettings {
    pub flow: bool,
    /// Liquid steps per tick at most (a fire step counts as `FIRE_UPDATE_COST`); the rest
    /// waits for the next tick.
    pub updates_per_tick: u32,
}

impl Default for FluidSettings {
    fn default() -> Self {
        Self {
            flow: true,
            updates_per_tick: 2048,
        }
    }
}

pub struct BlockUpdates {
    rules: Arc<UpdateRules>,
    settings: FluidSettings,
    fire: FireSettings,
    /// World seed mixed with the dimension: each world and dimension burns its own way.
    seed: u64,
    /// Age of each burning fire (0 to 15). When its column unloads, the fire's planned
    /// step is dropped and its age forgotten; `wake_fires` starts it again on reload.
    fire_ages: HashMap<BlockPos, u8>,
    /// Planned updates by (tick, order of planning): deterministic.
    queue: BTreeMap<(u64, u64), BlockPos>,
    planned: HashMap<BlockPos, (u64, u64)>,
    next_order: u64,
    now: u64,
    /// Changes still to propagate (with the block they replaced), kept to reuse its
    /// memory.
    pending: Vec<(BlockPos, BlockId, BlockId)>,
    integrity: Integrity,
    /// Blocks taken away by the simulation that leave their item (a torch without its
    /// wall, a plant crushed by a falling block), until the game lays the items.
    popped: Vec<(BlockPos, BlockId)>,
    /// Where falling blocks came to rest, until the game moves what stood there.
    landed: Vec<BlockPos>,
}

impl BlockUpdates {
    pub fn new(rules: Arc<UpdateRules>, settings: FluidSettings) -> Self {
        Self {
            rules,
            settings,
            fire: FireSettings::default(),
            seed: 0,
            fire_ages: HashMap::new(),
            queue: BTreeMap::new(),
            planned: HashMap::new(),
            next_order: 0,
            now: 0,
            pending: Vec::new(),
            integrity: Integrity::default(),
            popped: Vec::new(),
            landed: Vec::new(),
        }
    }

    pub fn rules(&self) -> &UpdateRules {
        &self.rules
    }

    /// Turning the flow off forgets the active liquids: they stay as they are.
    pub fn set_settings(&mut self, settings: FluidSettings) {
        self.settings = settings;
    }

    pub fn set_fire_settings(&mut self, settings: FireSettings) {
        self.fire = settings;
    }

    pub fn set_structure_settings(&mut self, settings: StructureSettings) {
        self.integrity.set_settings(settings);
    }

    pub fn structure_settings(&self) -> StructureSettings {
        self.integrity.settings()
    }

    /// The blocks set until `None` come from a blast: what they held falls no farther than
    /// its radius, nor than that of the world.
    pub fn shake_from(&mut self, blast: Option<(BlockPos, u16)>) {
        let widest = self.integrity.settings().radius;
        let origin = blast.map(|(at, radius)| structure::Origin {
            at,
            radius: radius.min(widest),
        });
        self.integrity.cascade_from(origin);
    }

    /// Blocks taken away that leave their item, since the last call.
    pub fn take_popped(&mut self) -> Vec<(BlockPos, BlockId)> {
        std::mem::take(&mut self.popped)
    }

    /// Where blocks fell to, since the last call.
    pub fn take_landed(&mut self) -> Vec<BlockPos> {
        std::mem::take(&mut self.landed)
    }

    pub fn set_seed(&mut self, world_seed: u64, dimension: &DimensionId) {
        self.seed = world_seed ^ stable_hash(&dimension.to_string());
    }

    /// Blocks waiting for an update (a structure to look at counts as one).
    pub fn active(&self) -> usize {
        self.queue.len() + usize::from(!self.integrity.is_idle())
    }

    /// Sets a block and lets its neighbours react; every change made is appended to
    /// `changes`. `false` (and nothing changed) when the block is not loaded.
    pub fn set_block(
        &mut self,
        world: &mut impl BlockAccess,
        pos: BlockPos,
        block: BlockId,
        changes: &mut Vec<BlockChange>,
    ) -> bool {
        let old = world.block(pos).unwrap_or(BlockId::AIR);
        let block = (self.rules.set_by(block, old))
            .or_else(|| {
                let near = |side| cell(world, pos.neighbour(side));
                self.rules.joined(block, near)
            })
            .unwrap_or(block);
        if !world.set_block(pos, block) {
            return false;
        }
        let mut pending = std::mem::take(&mut self.pending);
        pending.push((pos, old, block));
        while let Some((pos, old, block)) = pending.pop() {
            changes.push((pos, block));
            self.integrity.note(self.rules.structure(), pos, old, block);
            self.fire_ages.remove(&pos);
            self.plan_block(pos, block);
            for face in Face::ALL {
                let neighbour = pos.neighbour(face);
                if let Some((old, dropped)) = self.react(world, neighbour) {
                    pending.push((neighbour, old, dropped));
                }
            }
        }
        self.pending = pending;
        true
    }

    /// Advances one tick: runs the liquid and fire updates due, within the budget.
    pub fn tick(&mut self, world: &mut impl BlockAccess, changes: &mut Vec<BlockChange>) {
        self.now += 1;
        let mut spent = 0;
        while spent < self.settings.updates_per_tick {
            spent += 1;
            let Some((&(tick, order), &pos)) = self.queue.first_key_value() else {
                break;
            };
            if tick > self.now {
                break;
            }
            self.queue.remove(&(tick, order));
            self.planned.remove(&pos);
            match cell(world, pos) {
                Cell::Block(block) if self.rules.fire(block).is_some() => {
                    spent += FIRE_UPDATE_COST - 1;
                    self.update_fire(world, pos, changes);
                }
                Cell::Block(_) if self.settings.flow => self.update_fluid(world, pos, changes),
                _ => {
                    self.fire_ages.remove(&pos);
                }
            }
        }
        self.collapse(world, changes);
    }

    /// Blocks left out of reach by the changes fall straight down.
    fn collapse(&mut self, world: &mut impl BlockAccess, changes: &mut Vec<BlockChange>) {
        let rules = Arc::clone(&self.rules);
        for (pos, origin) in self.integrity.fallers(world, rules.structure()) {
            self.integrity.cascade_from(Some(origin));
            self.fall(world, pos, changes);
        }
        self.integrity.cascade_from(None);
    }

    /// The block at `pos` falls straight down; what it crushes leaves its item.
    fn fall(
        &mut self,
        world: &mut impl BlockAccess,
        pos: BlockPos,
        changes: &mut Vec<BlockChange>,
    ) {
        let rules = Arc::clone(&self.rules);
        let Some(block) = world.block(pos) else {
            return;
        };
        let Some(landing) = structure::landing(world, rules.structure(), pos) else {
            return;
        };
        if !self.set_block(world, pos, BlockId::AIR, changes) {
            return;
        }
        let crushed = world
            .block(landing)
            .filter(|&b| rules.structure().is_crushed(b));
        if self.set_block(world, landing, block, changes) {
            self.popped.extend(crushed.map(|b| (landing, b)));
            self.landed.push(landing);
        }
    }

    /// A neighbour changed: the block joins it, wakes up or goes. Returns the block and
    /// what replaced it, already written.
    fn react(&mut self, world: &mut impl BlockAccess, pos: BlockPos) -> Option<(BlockId, BlockId)> {
        let Cell::Block(block) = cell(world, pos) else {
            return None;
        };
        self.plan_block(pos, block);
        if self.rules.fire(block).is_some() {
            let out = self.fire_can_stay(world, pos) == Some(false);
            return (out && world.set_block(pos, BlockId::AIR)).then_some((block, BlockId::AIR));
        }
        let joined = self
            .rules
            .joined(block, |side| cell(world, pos.neighbour(side)));
        if let Some(joined) = joined {
            return world.set_block(pos, joined).then_some((block, joined));
        }
        if !self.rules.has_support_rule(block) {
            return None;
        }
        let supported = self
            .rules
            .is_supported(block, |side| cell(world, pos.neighbour(side)))?;
        let popped = !supported && world.set_block(pos, BlockId::AIR);
        if popped {
            self.popped.push((pos, block));
        }
        popped.then_some((block, BlockId::AIR))
    }

    fn plan_block(&mut self, pos: BlockPos, block: BlockId) {
        if let Some(fire) = self.rules.fire(block) {
            self.plan_fire(pos, fire);
        } else if self.settings.flow {
            self.plan_fluid(pos, block);
        }
    }

    fn plan_fluid(&mut self, pos: BlockPos, block: BlockId) {
        let delay = self
            .rules
            .fluid_state(block)
            .and_then(|state| self.rules.fluid(state.source))
            .map(|fluid| u64::from(fluid.tick_rate));
        if let Some(delay) = delay {
            self.plan(pos, self.now + delay);
        }
    }

    /// Keeps the earliest of two plans for the same block.
    fn plan(&mut self, pos: BlockPos, tick: u64) {
        if let Some(&old) = self.planned.get(&pos) {
            if old.0 <= tick {
                return;
            }
            self.queue.remove(&old);
        }
        let key = (tick, self.next_order);
        self.next_order += 1;
        self.queue.insert(key, pos);
        self.planned.insert(pos, key);
    }
}

/// FNV-1a: the same on every machine and Rust version, unlike `DefaultHasher`.
fn stable_hash(text: &str) -> u64 {
    text.bytes().fold(0xCBF2_9CE4_8422_2325, |hash, byte| {
        (hash ^ u64::from(byte)).wrapping_mul(0x0100_0000_01B3)
    })
}

/// How the simulation sees `pos` in `world`.
pub fn cell(world: &impl BlockAccess, pos: BlockPos) -> Cell {
    if !world.contains(pos) {
        return Cell::Wall;
    }
    world.block(pos).map_or(Cell::Unloaded, Cell::Block)
}
