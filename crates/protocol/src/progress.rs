use serde::{Deserialize, Serialize};
use strata_core::id::Identifier;

/// What the progress screen shows of a player's advancements.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct ProgressView {
    /// The world records progress (game rule `advancements`, not in creative).
    pub recording: bool,
    pub done: Vec<Identifier>,
    /// How many criteria are met, for advancements started but not made.
    pub met: Vec<(Identifier, u8)>,
    /// The heads found, by name.
    pub heads: Vec<Identifier>,
}
