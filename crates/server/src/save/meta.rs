use super::stacks::SavedInventory;
use serde::{Deserialize, Serialize};
use strata_core::generation::WorldgenSettings;
use strata_core::id::Identifier;
use strata_core::inventory::DurabilityMode;
use strata_core::physics::Body;
use strata_core::structure::StructureSettings;
use strata_core::survival::SurvivalOptions;
use strata_core::updates::{FireSettings, FluidSettings};
use strata_protocol::GameMode;

/// Bumped on any incompatible change of the files of a world. No migration before v1.0:
/// an older world gets a clear message instead of a crash.
pub const FORMAT_VERSION: u32 = 1;

/// `world.ron`: what the world list shows and what the server needs to start.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename = "World")]
pub struct WorldMeta {
    pub format: u32,
    pub game_version: String,
    pub name: String,
    pub seed: u64,
    /// As typed by the player (shown by `/seed`).
    pub seed_text: String,
    /// The mode new players start in (each player's own is in `player.ron`).
    pub mode: GameMode,
    pub border: i32,
    /// Seconds since the Unix epoch.
    pub created: i64,
    pub last_played: i64,
    pub play_ticks: u64,
    /// World time in ticks since the first sunrise: the days go on counting (moon phases).
    #[serde(default)]
    pub day_time: u64,
    /// World option: the time of day goes on (otherwise it stays where `/time` put it).
    #[serde(default = "yes")]
    pub day_cycle: bool,
    /// World option: liquids flow (and how many update per tick).
    #[serde(default)]
    pub fluids: FluidSettings,
    /// World option: fire spreads and destroys what burns.
    #[serde(default)]
    pub fire: FireSettings,
    /// World option: cheating commands (`/give`, `/gamemode`…) may be used. Absent in
    /// older worlds: allowed in creative ones (see `commands_allowed`).
    #[serde(default)]
    pub commands: Option<bool>,
    /// World option: recipes are learnt by playing; otherwise all are known.
    #[serde(default = "yes")]
    pub discover_recipes: bool,
    /// World option: worn-out items break, or stay useless until repaired.
    #[serde(default)]
    pub durability: DurabilityMode,
    /// World option: equipment may give movement abilities (double jump, dash, climbing).
    #[serde(default = "yes")]
    pub gear_mobility: bool,
    /// World option: magnet upgrades of chests and barrels draw the items lying around.
    #[serde(default = "yes")]
    pub storage_magnets: bool,
    /// Where players start and wake after fainting (feet), found once by the generator;
    /// older worlds find it at their next opening.
    #[serde(default)]
    pub spawn: Option<[f64; 3]>,
    /// The dimension the spawn point stands in; older worlds take the one they open in.
    #[serde(default)]
    pub spawn_dimension: Option<strata_core::id::Identifier>,
    /// World options: hunger, thirst and stamina, and how fast they go down.
    #[serde(default)]
    pub survival: SurvivalOptions,
    /// World type and generation settings; older worlds are of the pack's normal type.
    #[serde(default)]
    pub generation: WorldgenSettings,
    /// World option: what becomes of a player's belongings at death.
    #[serde(default)]
    pub on_death: strata_core::survival::DeathItems,
    /// World option: one life only (the world can no longer be played after a death).
    #[serde(default)]
    pub hardcore: bool,
    /// Hardcore, and its player died: it can only be watched as a spectator.
    #[serde(default)]
    pub locked: bool,
    /// A cheating command was used (shown in the world list; progress still counts).
    #[serde(default)]
    pub commands_used: bool,
    /// World option: what becomes of the belongings at death outside Terra (v0.10).
    #[serde(default)]
    pub away_death: strata_core::survival::AwayDeath,
    /// World option: creatures appear by themselves.
    #[serde(default = "yes")]
    pub creature_spawning: bool,
    /// World option: monsters appear and attack first.
    #[serde(default = "yes")]
    pub monsters: bool,
    /// World option: how much more dangerous it is far from lights and buildings, in
    /// percent (0: the same everywhere).
    #[serde(default = "as_the_packs_say")]
    pub wild_danger: u16,
    /// World option: creatures may change blocks (cows eat the grass).
    #[serde(default = "yes")]
    pub creatures_change_blocks: bool,
    /// World option: monsters break down doors.
    #[serde(default)]
    pub monsters_break_doors: strata_core::spawning::MonsterDoors,
    /// World option: explosions break blocks (creatures' also need
    /// `creatures_change_blocks`).
    #[serde(default = "yes")]
    pub explosions_break_blocks: bool,
    /// World options: companions that go along at once (`None`: the packs'), and what
    /// becomes of one beaten.
    #[serde(default)]
    pub companion_limit: Option<u32>,
    #[serde(default)]
    pub companion_death: strata_core::companion::CompanionDeath,
    /// World option: seconds items stay on the ground (`None`: the packs', 0: forever).
    #[serde(default)]
    pub item_lifetime: Option<u32>,
    /// World options: what is learnt by playing besides recipes.
    #[serde(default)]
    pub discovery: strata_core::discovery::Discovery,
    /// World option: blocks reaching out too far from their support fall. Off in worlds
    /// made before it existed, so that their buildings stay up.
    #[serde(default = "StructureSettings::older_world")]
    pub structure: StructureSettings,
    /// World option: a new player wakes in a small camp near the spawn point (survival
    /// and adventure). Off in worlds made before it existed.
    #[serde(default)]
    pub start_camp: bool,
    /// The starting camp, once laid out: its tent is the respawn point until a bed is.
    #[serde(default)]
    pub camp: Option<SavedCamp>,
    /// The starting camp was laid out (or tried) once: never again, even when its tent
    /// is gone and `camp` forgotten.
    #[serde(default)]
    pub camp_laid: bool,
    /// World option: the progress tree is recorded.
    #[serde(default = "yes")]
    pub advancements: bool,
}

/// The starting camp in a save: the dimension, its tent (if the camp has one) and where
/// the player wakes.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename = "Camp")]
pub struct SavedCamp {
    pub dimension: Identifier,
    pub tent: Option<[i32; 3]>,
    pub wake: [i32; 3],
}

/// A place in a save: its dimension and block.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename = "Place")]
pub struct SavedPlace {
    pub dimension: Identifier,
    pub pos: [i32; 3],
}

fn yes() -> bool {
    true
}

fn as_the_packs_say() -> u16 {
    100
}

impl WorldMeta {
    /// Whether cheating commands may be used; an older world decides once, from its mode.
    pub fn may_cheat(&self) -> bool {
        self.commands.unwrap_or(self.mode == GameMode::Creative)
    }

    /// `may_cheat`, from now on whatever the mode.
    pub fn commands_allowed(&mut self) -> bool {
        *self.commands.get_or_insert(self.mode == GameMode::Creative)
    }
}

/// Only the version, readable whatever the rest of the file looks like.
#[derive(Debug, Deserialize)]
#[serde(rename = "World")]
pub struct FormatOnly {
    pub format: u32,
}

/// `player.ron`: the one character of the world.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename = "Player")]
pub struct PlayerData {
    pub dimension: Identifier,
    pub body: Body,
    /// Yaw and pitch, in radians.
    #[serde(default)]
    pub look: [f32; 2],
    /// The inventory (v0.3); older worlds only have `hotbar`.
    #[serde(default)]
    pub inventory: Option<SavedInventory>,
    /// Hotbar of worlds saved before v0.3: item identifiers, one of each.
    #[serde(default)]
    pub hotbar: Vec<Option<Identifier>>,
    #[serde(default)]
    pub selected: usize,
    /// The boat the player sits in: its index in the dimension's saved boats.
    #[serde(default)]
    pub boat: Option<usize>,
    /// Recipes learnt, by identifier (the starting ones are added at every load).
    #[serde(default)]
    pub recipes: Vec<Identifier>,
    /// Health, needs and effects (v0.3); older worlds start with full gauges.
    #[serde(default)]
    pub vitals: Option<SavedVitals>,
    /// All the experience points gathered and not spent (v0.3).
    #[serde(default)]
    pub experience: u32,
    /// Saved while the death screen was up: still dead at the next opening.
    #[serde(default)]
    pub death: Option<strata_protocol::DeathView>,
    /// The bed the player comes back to: its dimension and foot.
    #[serde(default)]
    pub respawn_bed: Option<SavedBed>,
    /// What the player has done (v0.3).
    #[serde(default)]
    pub statistics: strata_core::stats::Statistics,
    /// The player's own mode; older worlds use the world's.
    #[serde(default)]
    pub mode: Option<GameMode>,
    /// Items understood and uses counted toward the others (v0.3, milestone 13).
    #[serde(default)]
    pub studies: SavedStudies,
    /// Messages copied into the journal, in the order read (v0.3, milestone 14).
    #[serde(default)]
    pub journal: Vec<Identifier>,
    /// Places marked by the maps read.
    #[serde(default)]
    pub marks: Vec<SavedPlace>,
    /// Advancements made and criteria met (v0.3, milestone 15); older worlds start
    /// with none, and what the player holds or has counted is made at the first check.
    #[serde(default)]
    pub progress: strata_core::advancement::SavedProgress,
    /// Companions put away, lost on the way or at rest (v0.4).
    #[serde(default)]
    pub companions: Vec<(super::SavedMob, crate::game::Absence)>,
}

/// A player's studies by item identifier; items of a pack gone are kept as they are.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct SavedStudies {
    #[serde(default)]
    pub studied: Vec<Identifier>,
    #[serde(default)]
    pub uses: std::collections::BTreeMap<Identifier, u16>,
}

/// The survival gauges of a player as saved.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct SavedVitals {
    pub health: f32,
    pub needs: strata_core::survival::Needs,
    #[serde(default)]
    pub effects: strata_core::survival::StatusEffects,
    #[serde(default)]
    pub temperature: strata_core::survival::temperature::BodyTemperature,
}

/// A bed in a save: the dimension it stands in and its foot.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename = "Bed")]
pub struct SavedBed {
    pub dimension: Identifier,
    pub foot: [i32; 3],
}
