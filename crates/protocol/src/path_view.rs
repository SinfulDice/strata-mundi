use serde::{Deserialize, Serialize};

/// How a creature gets on towards its aim (debugging).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum TravelView {
    Idle,
    Searching,
    Going,
    Arrived,
    Partial,
    Blocked,
    Lost,
}

/// The way of a creature, to draw it (debugging).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct PathView {
    pub state: TravelView,
    /// Where it was told to go when its way was looked for.
    pub goal: Option<[f64; 3]>,
    /// The places left to go through, the next one first.
    pub points: Vec<[f64; 3]>,
    /// The way leads there, and not only near.
    pub complete: bool,
}
