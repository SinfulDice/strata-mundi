//! Authoritative simulation. The client only sends intents; the server decides.

mod clock;
mod commands;
mod ecs;
mod game;
mod gamerules;
mod generation;
mod integrated;
mod loader;
mod mining_rules;
#[cfg(feature = "bench")]
pub mod mob_bench;
mod persistence;
mod rules;
pub mod save;
#[cfg(feature = "bench")]
pub mod spawn_bench;
mod start_camp;
mod systems;

pub use clock::{TICK_DURATION, TICKS_PER_SECOND, TickClock};
pub use integrated::{IntegratedServer, ServerConfig};
pub use persistence::WorldSettings;
pub use rules::BlockRules;
