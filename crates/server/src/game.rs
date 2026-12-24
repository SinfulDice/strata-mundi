//! The authoritative game state: players (ECS entities) and the blocks around them.

mod actions;
mod advancements;
mod anvil;
mod bag_world;
mod bags;
mod banners;
mod bed;
mod bench;
mod block_entities;
mod boat;
mod bucket;
mod camp;
mod combat;
mod consume;
mod containers;
mod crafting;
mod damage;
mod death;
mod drops;
mod dummy;
mod entity_map;
mod equipment;
mod experience;
mod falls;
mod furnaces;
mod grill;
mod hammer;
mod instruments;
mod inventory;
mod joinery;
mod kits;
mod knowledge;
mod landmarks;
mod magnets;
mod mining;
mod mobs;
mod modes;
mod notes;
mod orbs;
mod paintings;
mod placing;
mod player;
mod policy;
mod rewards;
mod rope;
mod seat_exit;
mod seats;
mod settling;
mod setup;
mod shelves;
mod signs;
mod slot_edits;
mod start_camp;
mod stats;
mod storage;
mod study;
mod temperature;
mod terrain;
mod tomb;
mod vitals;
mod vitals_save;
mod vitals_view;
mod work;
mod world_settings;

pub use containers::{BlockEntity, OpenWindow};
pub use crafting::CraftWindow;
pub use entity_map::BlockEntities;
pub use mobs::Detail;
#[cfg(feature = "bench")]
pub use mobs::mob_movement;
pub use start_camp::CampSite;
#[cfg(feature = "bench")]
pub use terrain::WorldTerrain;

use crate::ecs::{Ecs, Entity};
use crate::loader::{Bounded, ColumnLoader};
use crate::rules::BlockRules;
use crate::systems::{boat_movement, player_movement, wake_boats};
use glam::DVec3;
use std::collections::{BTreeMap, HashMap};
#[cfg(test)]
use strata_core::content::BlockId;
use strata_core::content::ItemId;
use strata_core::coords::BlockPos;
use strata_core::inventory::DurabilityMode;
use strata_core::physics::{Body, MovementSettings};
pub use strata_core::updates::BlockChange;
use strata_core::updates::BlockUpdates;
#[cfg(test)]
use strata_protocol::GameMode;
use strata_protocol::{FurnaceView, ServerMessage};

/// Farthest a player may break or place, measured from the eyes to the block centre
/// (a little more than the client's reach, for rounding).
const MAX_REACH: f64 = 6.0;
const MAX_QUEUED_INPUTS: usize = 40;
/// Ticks between two block actions of one player (10 per second at most).
const ACTION_TICKS: u64 = 2;

pub struct Game {
    pub ecs: Ecs,
    pub player: Entity,
    pub rules: BlockRules,
    /// Half-width of the world, in blocks.
    pub border: i32,
    /// Columns the player's client has around them (refusals tell only about those).
    view_distance: u32,
    updates: BlockUpdates,
    pub(crate) tick: u64,
    /// News for the clients (entities, action answers), taken by the server after each
    /// tick or message, after the block changes.
    messages: Vec<ServerMessage>,
    /// Contents of the container blocks of the dimension.
    pub block_entities: BlockEntities,
    /// The inventory changed since the last messages were taken.
    inventory_dirty: bool,
    /// Mixed with the block and the tick for each loot roll.
    loot_seed: u64,
    /// Patterns of the banners taken down, until their items are dropped.
    torn: Vec<(ItemId, strata_core::inventory::ItemData)>,
    /// The crafting grid changed since the last messages were taken.
    craft_dirty: bool,
    /// World option: recipes are learnt by playing.
    discover_recipes: bool,
    /// World option: what becomes of worn-out items.
    pub durability: DurabilityMode,
    /// Recipes learnt whose pack is gone, saved again as they were.
    pub unknown_recipes: Vec<strata_core::id::Identifier>,
    /// Studies of items whose pack is gone, saved again as they were.
    unknown_studies: crate::save::SavedStudies,
    /// Furnaces burning or cooling: only these are stepped each tick, with their speed
    /// (computed again when `None`).
    furnaces: BTreeMap<BlockPos, Option<strata_core::cooking::FurnaceStats>>,
    /// Grills with food cooking on them.
    grills: std::collections::BTreeSet<BlockPos>,
    /// Active furnaces whose column unloaded, woken when it comes back.
    waiting_furnaces: HashMap<strata_core::coords::ColumnPos, Vec<BlockPos>>,
    /// Fire and cooking of the open furnace, as the client last knew them.
    furnace_view: Option<FurnaceView>,
    /// Stats of the hand and the armour, upgrades counted.
    stats_cache: strata_core::upgrade::StatsCache,
    /// What is worn, until a worn slot changes.
    worn_cache: strata_core::worn::WornCache,
    /// Chests and barrels with a magnet upgrade.
    magnets: magnets::Magnets,
    /// The strongest magnet among the player's bags, until the inventory changes.
    bag_magnet: Option<Option<(f32, u16)>>,
    /// World options of the survival gauges.
    survival_options: strata_core::survival::SurvivalOptions,
    /// The world's spawn point (feet).
    spawn: DVec3,
    /// Biome names by `BiomeId` (salt water).
    biomes: Vec<strata_core::id::Identifier>,
    /// The gauges as the client last knew them.
    vitals_sent: Option<strata_protocol::VitalsView>,
    /// The landmarks as the client last knew them.
    landmarks_sent: Option<Vec<strata_protocol::Landmark>>,
    /// Something a landmark depends on moved since they were last sent.
    landmarks_stale: bool,
    /// The dimension the spawn point stands in (any, until known).
    spawn_dimension: Option<strata_core::id::Identifier>,
    /// Signed on books (the client's setting).
    player_name: String,
    /// 0 at night, 1 by day (temperature).
    daylight: f32,
    /// The dimension simulated (temperature shifts by dimension).
    dimension: Option<strata_core::id::Identifier>,
    /// World option: what becomes of the belongings at death.
    death_items: strata_core::survival::DeathItems,
    /// World option: one life only.
    hardcore: bool,
    /// The death screen is up (the player waits to respawn).
    dead: Option<strata_protocol::DeathView>,
    /// The last kind of harm the player took (the death message tells it).
    last_harm: Option<strata_core::id::Identifier>,
    /// The bed the player comes back to: its dimension and foot.
    bed: Option<(Option<strata_core::id::Identifier>, BlockPos)>,
    /// Came back on a bed not loaded yet: checked once its column arrives.
    bed_check: bool,
    /// The night was slept through: the server moves the time to the morning.
    morning_due: bool,
    /// What the player has done.
    stats: strata_core::stats::Statistics,
    /// Hardcore and dead: the player only watches, as a spectator.
    locked: bool,
    /// World options: what is learnt by playing besides recipes.
    discovery: strata_core::discovery::Discovery,
    /// World option: seconds items stay on the ground (`None`: the packs').
    item_lifetime: Option<u32>,
    /// The world must be saved now (a hardcore death).
    save_due: bool,
    /// Messages copied into the journal, in the order read.
    journal: Vec<strata_core::id::Identifier>,
    /// Places marked by the maps read: their dimension and block.
    marks: Vec<(Option<strata_core::id::Identifier>, BlockPos)>,
    /// The starting camp, whose tent is the respawn point until a bed is.
    camp: Option<start_camp::CampSite>,
    /// Came back to a camp whose tent is not loaded yet: checked once it arrives.
    camp_check: bool,
    /// The advancements made and the criteria met.
    progress: strata_core::advancement::ProgressState,
    /// Without the tree: what its recipes still to teach wait for (`rewards.rs`).
    recipe_progress: strata_core::advancement::ProgressState,
    /// World option: the progress tree is recorded.
    advancements_on: bool,
    /// The progress as the client last knew it (revision, recording).
    progress_sent: Option<(u64, bool)>,
    /// Blocks from the player within which creatures are fully simulated.
    creature_distance: f64,
    /// The searches of ways going on for creatures.
    paths: mobs::Paths,
    /// The blocks changed until this one have already woken the creatures around them.
    stirred: u64,
    /// While debugging, the ways of creatures as the client knows them.
    path_views: Option<HashMap<Entity, strata_protocol::PathView>>,
}

impl Game {
    /// The player left: their entity and all its components go away.
    pub fn remove_player(&mut self) {
        self.ecs.despawn(self.player);
    }

    pub fn player_body(&self) -> Option<&Body> {
        self.ecs.bodies.get(self.player)
    }

    pub fn movement(&self) -> Option<MovementSettings> {
        self.ecs.controls.get(self.player).map(|c| c.movement)
    }

    /// Runs one tick of player and boat physics, liquids and fire; returns the blocks changed.
    pub fn tick(&mut self, loader: &mut ColumnLoader) -> Vec<BlockChange> {
        self.tick += 1;
        self.apply_equipment();
        self.knowledge_tick();
        let border = self.border;
        let terrain = terrain::WorldTerrain::new(loader, &self.rules, border);
        let before = self.player_body().map(|body| body.position);
        let dismounts = player_movement(&mut self.ecs, &terrain);
        for rider in dismounts {
            self.dismount(loader, rider);
        }
        self.seats_tick(loader);
        let terrain = terrain::WorldTerrain::new(loader, &self.rules, border);
        let moved = boat_movement(&mut self.ecs, &self.rules, &terrain);
        self.report_moves(&moved);
        self.count_moves(before);
        self.drops_tick(loader);
        self.orbs_tick(loader);
        self.dummies_tick(loader);
        let mut changes = self.mobs_tick(loader);
        self.magnets_tick(loader);
        changes.extend(self.run_queued_actions(loader));
        self.vitals_tick(loader);
        self.send_landmarks();
        changes.extend(self.death_check(loader));
        changes.extend(self.sleep_tick(loader));
        self.check_bed_arrival(loader);
        self.check_camp_arrival(loader);
        changes.extend(self.mining_tick(loader));
        changes.extend(self.furnaces_tick(loader));
        self.grills_tick(loader);
        self.progress_tick(loader);
        let arrived = loader.take_arrived();
        for &pos in &arrived {
            self.wake_column_furnaces(pos);
            self.wake_column_mobs(loader, pos);
            if let Some(column) = loader.column(pos) {
                self.updates.wake_fires(column);
            }
        }
        let mut world = Bounded { loader, border };
        let ticked = changes.len();
        self.updates.tick(&mut world, &mut changes);
        self.settle_blocks(loader, ticked, &mut changes);
        self.settle_arrived_paintings(loader, &arrived, &mut changes);
        self.forget_heat(&changes, !arrived.is_empty());
        wake_boats(&mut self.ecs, &self.rules, &changes);
        self.settle_block_entities(loader, &changes[ticked..]);
        changes
    }

    pub fn last_sequence(&self) -> u32 {
        self.ecs
            .controls
            .get(self.player)
            .map_or(0, |c| c.last_sequence)
    }
}

#[cfg(test)]
mod advancement_tests;
#[cfg(test)]
mod anvil_tests;
#[cfg(test)]
mod bag_tests;
#[cfg(test)]
mod bag_upkeep_tests;
#[cfg(test)]
mod banners_tests;
#[cfg(test)]
mod bed_tests;
#[cfg(test)]
mod book_tests;
#[cfg(test)]
mod camp_tests;
#[cfg(test)]
mod clothes_tests;
#[cfg(test)]
mod combat_tests;
#[cfg(test)]
mod conservation_tests;
#[cfg(test)]
mod consume_tests;
#[cfg(test)]
mod crafting_tests;
#[cfg(test)]
mod death_tests;
#[cfg(test)]
mod dye_tests;
#[cfg(test)]
mod equipment_tests;
#[cfg(test)]
mod experience_furnace_tests;
#[cfg(test)]
mod experience_tests;
#[cfg(test)]
mod family_tests;
#[cfg(test)]
mod furnace_tests;
#[cfg(test)]
mod gear_tests;
#[cfg(test)]
mod grill_tests;
#[cfg(test)]
mod hammer_tests;
#[cfg(test)]
#[allow(clippy::unwrap_used)]
mod input_order_tests;
#[cfg(test)]
mod instruments_tests;
#[cfg(test)]
mod inventory_tests;
#[cfg(test)]
mod joinery_tests;
#[cfg(test)]
mod knowledge_tests;
#[cfg(test)]
mod looks_tests;
#[cfg(test)]
mod mining_tests;
#[cfg(test)]
mod mob_detail_tests;
#[cfg(test)]
mod mob_edge_tests;
#[cfg(test)]
mod mob_life_tests;
#[cfg(test)]
mod mob_path_tests;
#[cfg(test)]
mod mob_tests;
#[cfg(test)]
mod mob_way_tests;
#[cfg(test)]
mod mobility_tests;
#[cfg(test)]
mod modes_tests;
#[cfg(test)]
mod paintings_tests;
#[cfg(test)]
mod placing_tests;
#[cfg(test)]
mod reward_tests;
#[cfg(test)]
mod rope_tests;
#[cfg(test)]
mod seat_exit_tests;
#[cfg(test)]
mod seat_tests;
#[cfg(test)]
#[allow(clippy::unwrap_used)]
mod shape_tests;
#[cfg(test)]
mod shelf_tests;
#[cfg(test)]
mod sign_tests;
#[cfg(test)]
mod start_camp_tests;
#[cfg(test)]
mod stats_tests;
#[cfg(test)]
mod storage_rule_tests;
#[cfg(test)]
mod storage_tests;
#[cfg(test)]
#[allow(clippy::unwrap_used)]
mod structure_tests;
#[cfg(test)]
mod temperature_tests;
#[cfg(test)]
mod tests;
#[cfg(test)]
mod tomb_tests;
#[cfg(test)]
mod vitals_tests;
