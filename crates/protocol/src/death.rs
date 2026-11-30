//! A player's death as the client shows it: the message, the score, where the belongings
//! went.

use serde::{Deserialize, Serialize};
use strata_core::coords::BlockPos;
use strata_core::id::Identifier;
use strata_core::survival::DeathItems;

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct DeathView {
    /// Translation key of the death message (`death-strata-fall-2`).
    pub message: String,
    /// The kind of harm that killed (`None`: unknown).
    pub cause: Option<Identifier>,
    /// Experience points gathered, as Minecraft counts the score.
    pub score: u32,
    /// Where the body fell (feet).
    pub position: [f64; 3],
    /// What became of the belongings, and the gravestone holding them.
    pub items: DeathItems,
    pub tomb: Option<BlockPos>,
    /// Hardcore: no coming back, the statistics are shown instead.
    pub hardcore: bool,
}
