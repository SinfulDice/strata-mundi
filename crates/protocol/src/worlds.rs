//! Worlds as the menus see them: listing, creating, opening.

use serde::{Deserialize, Serialize};
use strata_core::companion::CompanionDeath;
use strata_core::discovery::Discovery;
use strata_core::generation::WorldgenSettings;
use strata_core::inventory::DurabilityMode;
use strata_core::spawning::MonsterDoors;
use strata_core::survival::SurvivalOptions;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
pub enum GameMode {
    /// Every block available, flight, instant breaking.
    #[default]
    Creative,
    /// Blocks come from the inventory and go back into it when broken.
    Survival,
    /// Survival rules, but only blocks marked by the packs may be broken or placed.
    Adventure,
    /// Flies through blocks, unseen, touches nothing.
    Spectator,
}

impl GameMode {
    pub const ALL: [Self; 4] = [
        Self::Survival,
        Self::Creative,
        Self::Adventure,
        Self::Spectator,
    ];

    /// As typed after `/gamemode` and in translation keys.
    pub fn name(self) -> &'static str {
        match self {
            Self::Creative => "creative",
            Self::Survival => "survival",
            Self::Adventure => "adventure",
            Self::Spectator => "spectator",
        }
    }

    pub fn from_name(name: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|mode| mode.name() == name)
    }

    pub fn can_fly(self) -> bool {
        matches!(self, Self::Creative | Self::Spectator)
    }

    /// Nothing hurts, and the needs stay as they are.
    pub fn invulnerable(self) -> bool {
        matches!(self, Self::Creative | Self::Spectator)
    }

    /// Blocks without counting, instant breaking, every recipe and statistic known.
    pub fn is_creative(self) -> bool {
        self == Self::Creative
    }

    /// Acts on the world at all (breaks, places, uses, picks up).
    pub fn interacts(self) -> bool {
        self != Self::Spectator
    }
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
    /// Blocks reaching out too far from their support fall.
    pub structural_integrity: bool,
    /// Hunger, thirst and stamina, and how fast they go down.
    pub survival: SurvivalOptions,
    /// World type, sliders of the generation.
    pub generation: WorldgenSettings,
    /// What becomes of the belongings at death (dropped, in a gravestone, kept).
    pub on_death: strata_core::survival::DeathItems,
    /// One life only.
    pub hardcore: bool,
    /// What becomes of the belongings at death outside Terra (used from v0.10).
    pub away_death: strata_core::survival::AwayDeath,
    /// Creatures appear by themselves.
    pub creature_spawning: bool,
    /// Monsters appear, and attack first.
    pub monsters: bool,
    /// How much more dangerous it is far from lights and buildings, in percent.
    pub wild_danger: u16,
    /// Creatures may change blocks (cows eat the grass).
    pub creatures_change_blocks: bool,
    pub monsters_break_doors: MonsterDoors,
    pub explosions_break_blocks: bool,
    /// Companions that go along at once (`None`: as the packs say).
    pub companion_limit: Option<u32>,
    pub companion_death: CompanionDeath,
    /// Seconds items stay on the ground (`None`: as the packs say, 0: forever).
    pub item_lifetime: Option<u32>,
    /// What is learnt by playing besides recipes.
    pub discovery: Discovery,
    /// Cheating commands (`/gamemode`, `/gamerule`, `/give`…) may be used.
    pub commands: bool,
    /// A new player wakes in a small camp (survival and adventure).
    pub start_camp: bool,
    /// The progress tree is recorded (game rule `advancements`).
    pub advancements: bool,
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
    /// A cheating command was used in it.
    pub cheated: bool,
    /// One life only.
    pub hardcore: bool,
    /// Hardcore and its player died: it can only be watched.
    pub locked: bool,
}
