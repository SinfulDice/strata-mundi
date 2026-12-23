//! What there is to see of a player, whoever moves them: with the place, look and actions
//! of an entity (`EntityMoved`, `EntityLooked`, `EntityActed`), enough to draw them. The
//! client fills it for its own player; other players will come in a message (v1.0).

use serde::{Deserialize, Serialize};
use strata_core::content::ItemId;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct PlayerView {
    pub posture: Posture,
    pub sneaking: bool,
    /// Main hand, then the other one.
    pub held: [Option<ItemId>; 2],
    pub task: Option<Task>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
pub enum Posture {
    #[default]
    Standing,
    /// Jumping, falling, flying or treading water.
    Airborne,
    Swimming,
    /// On a ladder or a rope.
    Climbing,
    /// On a chair or in a boat.
    Sitting,
    /// Asleep, on their back.
    Lying,
}

/// What the main hand does for as long as it lasts.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum Task {
    Mining,
    /// Eating, drinking, applying.
    Consuming,
}
