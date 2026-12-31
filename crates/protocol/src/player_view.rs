//! What there is to see of a player, whoever moves them: with the place, look and actions
//! of an entity (`EntityMoved`, `EntityLooked`, `EntityActed`), enough to draw them. The
//! client fills it for its own player; other players will come in a message (v1.0).

use serde::{Deserialize, Serialize};
use strata_core::content::{EquipSlot, ItemId, SeenItem};

/// In the order of `EquipSlot::SEEN`.
pub type SeenWorn = [Option<SeenItem>; EquipSlot::SEEN.len()];

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct PlayerView {
    pub posture: Posture,
    pub sneaking: bool,
    /// Main hand, then the other one.
    pub held: [Option<ItemId>; 2],
    pub task: Option<Task>,
    /// What shows on the body.
    pub worn: SeenWorn,
}

impl PlayerView {
    pub fn worn_pieces(&self) -> Vec<(EquipSlot, SeenItem)> {
        let pieces = EquipSlot::SEEN.into_iter().zip(self.worn);
        pieces
            .filter_map(|(slot, item)| Some((slot, item?)))
            .collect()
    }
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
    /// Astride a mount.
    Riding,
    /// From a ceiling, by the feet.
    Hanging,
}

/// What the main hand does for as long as it lasts.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum Task {
    Mining,
    /// Eating, drinking, applying.
    Consuming,
    /// A bow.
    Drawing,
}
