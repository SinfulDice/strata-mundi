//! Every exchange between client and server is a serializable message, even in single player,
//! so that multiplayer (v2.0) only has to plug a network transport.

pub mod commands;
mod companion;
mod death;
mod entity;
pub mod gamerules;
mod inventory;
mod local;
mod messages;
mod mind_view;
mod path_view;
mod player_view;
mod progress;
mod vitals;
mod worlds;

pub use companion::{CompanionKey, CompanionRequest, CompanionView, CompanionsView, Whereabouts};
pub use death::DeathView;
pub use entity::{EntityState, LeashEnd, LeashView, Looks, MountView, NetEntity};
pub use inventory::{
    CompanionSheet, CraftingView, FurnaceView, InventoryRequest, MountSheet, OpenedContainer,
    StudyView, TankView,
};
pub use local::{ClientConnection, Disconnected, ServerConnection, local_pair};
pub use messages::{
    ActionId, BiomeInfo, BlockDisplay, COMPASS_TARGETS, ClientMessage, DAY_TIME_PERIOD, DayState,
    Landmark, MAX_PENDING_ACTIONS, ServerMessage, WorldAction,
};
pub use mind_view::MindView;
pub use path_view::{PathView, TravelView};
pub use player_view::{PlayerView, Posture, SeenWorn, Task};
pub use progress::ProgressView;
pub use strata_core::content::EntityAction;
pub use vitals::{
    Answer, EffectView, ExperienceView, HurtView, StrikeView, TemperatureView, VitalsView,
};
pub use worlds::{GameMode, NewWorld, WorldStatus, WorldSummary};

/// Bounds of `ClientMessage::ViewDistance`, in columns: the client asks for a little
/// more than it draws (its own margin).
pub const MIN_VIEW_DISTANCE: u32 = 2;
pub const MAX_VIEW_DISTANCE: u32 = 40;

/// Bounds of `ClientMessage::CreatureDistance`, in blocks.
pub const MIN_CREATURE_DISTANCE: u32 = 16;
pub const MAX_CREATURE_DISTANCE: u32 = 160;

/// Bound of `ClientMessage::CreatureLimit`.
pub const MAX_CREATURE_LIMIT: u32 = 200;

/// Highest « wild danger » of a world, in percent.
pub const MAX_WILD_DANGER: u16 = 200;

/// Whether the column `(dx, dz)` away from the player's lies in the loaded disc.
pub fn in_view_disc(dx: i32, dz: i32, view_distance: u32) -> bool {
    let r = view_distance as i32;
    dx * dx + dz * dz <= r * r + r
}

/// Bumped whenever a message changes in an incompatible way.
pub const PROTOCOL_VERSION: u32 = 30;
