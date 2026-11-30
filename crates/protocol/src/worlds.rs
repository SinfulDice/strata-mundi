//! Worlds as the menus see them: listing, creating, opening.

use serde::{Deserialize, Serialize};
use strata_core::generation::WorldgenSettings;
use strata_core::inventory::DurabilityMode;
use strata_core::survival::SurvivalOptions;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
pub enum GameMode {
    /// Every block available, flight, instant breaking.
    #[default]
    Creative,
    /// Blocks come from the inventory and go back into it when broken.
    Survival,
}

/// What the player chose on the "new world" screen.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct NewWorld {
    pub name: String,
    /// Any text; empty = random.
    pub seed: String,
    pub mode: GameMode,
    /// Half-width of the playable square, in blocks.
    pub border: i32,
    /// Liquids flow (they can be frozen later with `/fluids`).
    pub fluids: bool,
    /// The time of day goes on (it can be stopped later with `/daycycle`).
    pub day_cycle: bool,
    /// Fire lights new fires around it (`/fire spread`).
    pub fire_spread: bool,
    /// Burning blocks are consumed (`/fire destroy`).
    pub fire_destroy: bool,
    /// Recipes are learnt by playing (otherwise all are known from the start).
    pub discover_recipes: bool,
    /// Worn-out items break, or stay until repaired.
    pub durability: DurabilityMode,
    /// Equipment may give movement abilities.
    pub gear_mobility: bool,
    /// Magnet upgrades of chests and barrels draw the items lying around.
    pub storage_magnets: bool,
    /// Hunger, thirst and stamina, and how fast they go down.
    pub survival: SurvivalOptions,
    /// World type, sliders of the generation.
    pub generation: WorldgenSettings,
    /// What becomes of the belongings at death (dropped, in a gravestone, kept).
    pub on_death: strata_core::survival::DeathItems,
    /// One life only.
    pub hardcore: bool,
}

/// Whether a saved world can be opened by this version of the game.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum WorldStatus {
    Ready,
    /// Saved by an older, incompatible version (no migration before v1.0).
    TooOld,
    /// Saved by a newer version of the game.
    TooNew,
    /// The world description is missing or unreadable.
    Broken,
}

/// One line of the world list.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct WorldSummary {
    /// Folder name, unique.
    pub id: String,
    pub name: String,
    pub mode: GameMode,
    /// Seconds since the Unix epoch.
    pub last_played: i64,
    pub play_seconds: u64,
    /// PNG captured at the last save.
    pub icon: Option<Vec<u8>>,
    pub status: WorldStatus,
}
