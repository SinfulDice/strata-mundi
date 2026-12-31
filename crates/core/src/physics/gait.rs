//! What tells one body from another in the shared physics: its box, and how fast it goes
//! on land, in liquids and in the air. The player's own values are here; a creature's
//! come from its species (`MobDef`).

use super::TICK;
use serde::{Deserialize, Serialize};

/// A floating creature keeps under water what is below this part of the height of its eyes.
pub const WATERLINE: f64 = 0.8;

/// Under its waterline, the push up grows with the depth, over this part of its height.
pub const BUOYANT: f64 = 0.2;

/// Box and eyes of a body, in blocks.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct Stature {
    pub width: f64,
    pub height: f64,
    /// Height of the eyes above the feet.
    pub eyes: f64,
}

impl Stature {
    pub const PLAYER: Self = Self {
        width: 0.6,
        height: 1.8,
        eyes: 1.62,
    };

    pub fn scaled(self, scale: f64) -> Self {
        Self {
            width: self.width * scale,
            height: self.height * scale,
            eyes: self.eyes * scale,
        }
    }
}

impl Default for Stature {
    fn default() -> Self {
        Self::PLAYER
    }
}

/// Speeds in blocks per second.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Gait {
    pub walk: f64,
    pub sprint: f64,
    pub sneak: f64,
    pub fly: f64,
    pub fly_fast: f64,
    /// Going up or down, flying (or swimming, for an aquatic body).
    pub lift: f64,
    /// Speed wished in a liquid, which slows it further; an aquatic body's real speed.
    pub swim: f64,
    /// At home in liquids: it neither sinks nor floats there, and goes up and down with
    /// `jump` and `sneak`, without leaving the water.
    pub aquatic: bool,
    /// Share of the push up that `jump` gives in a liquid, 0 to 1.
    pub buoyancy: f64,
    /// Sneaking on the ground stops at the edges.
    pub careful: bool,
    /// Goes up ladders and ropes.
    pub climbs: bool,
    /// Fraction of the gap to the wished velocity closed each tick on the ground.
    pub grip: f64,
    /// Blocks per second².
    pub gravity: f64,
    /// Speed a jump starts with.
    pub jump: f64,
    /// Height climbed without jumping.
    pub step: f64,
}

pub const GRAVITY: f64 = 32.0;

impl Gait {
    /// The same, every speed of its own times `share`.
    pub fn faster(self, share: f64) -> Self {
        Self {
            walk: self.walk * share,
            sprint: self.sprint * share,
            sneak: self.sneak * share,
            fly: self.fly * share,
            fly_fast: self.fly_fast * share,
            lift: self.lift * share,
            swim: self.swim * share,
            ..self
        }
    }

    pub const PLAYER: Self = Self {
        walk: 4.317,
        sprint: 5.612,
        sneak: 1.31,
        fly: 10.9,
        fly_fast: 21.8,
        lift: 7.5,
        swim: 4.317,
        aquatic: false,
        buoyancy: 1.0,
        careful: true,
        climbs: true,
        grip: 0.6,
        gravity: GRAVITY,
        jump: 8.4,
        step: 0.5,
    };
}

/// The speed a jump of `height` blocks starts with (the first tick moves at full speed).
pub fn jump_speed(height: f64, gravity: f64) -> f64 {
    let half = TICK / 2.0;
    gravity * ((half * half + 2.0 * height.max(0.0) / gravity).sqrt() - half)
}

#[cfg(test)]
#[path = "gait_tests.rs"]
mod tests;
