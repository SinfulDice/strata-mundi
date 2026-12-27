use serde::{Deserialize, Serialize};

/// What a creature does and perceives (debugging).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct MindView {
    /// The behaviours going on, by their names in the pack: how it moves, how it strikes.
    pub moves: Option<String>,
    pub acts: Option<String>,
    /// Where it believes the one it deals with is.
    pub target: Option<[f64; 3]>,
    /// Its health, now and full.
    pub health: [f32; 2],
    pub eyes: [f64; 3],
    /// Yaw and pitch, in radians.
    pub look: [f32; 2],
    /// How far it sees by full light, how wide in degrees, and how far it hears steps.
    pub sight: f32,
    pub cone: f32,
    pub hearing: f32,
}
