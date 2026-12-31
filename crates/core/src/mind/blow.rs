//! Blows, leaps and shots. Distances in blocks, times in seconds.

use super::brick::{MAX_DISTANCE, MAX_SECONDS, Who};
use crate::id::Identifier;
use serde::Deserialize;

const MAX_DAMAGE: f32 = 10_000.0;

/// A blow.
#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Strike {
    pub whom: Vec<Who>,
    pub damage: f32,
    /// Between the two bodies.
    pub reach: f64,
    /// From a blow to the next.
    pub every: f32,
    /// From the start of the move to the blow: time to step aside.
    #[serde(default)]
    pub windup: f32,
    /// Share of the push of a player's full blow.
    #[serde(default = "one")]
    pub knockback: f32,
}

/// A leap on someone, and a blow if it reaches them.
#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Pounce {
    pub whom: Vec<Who>,
    pub damage: f32,
    /// It leaps from no nearer and no farther.
    pub range: (f64, f64),
    /// Of the leap, along the ground, in blocks per second.
    pub speed: f64,
    /// Before its next blow, whatever it is.
    pub every: f32,
    /// It gathers itself before it leaps.
    #[serde(default)]
    pub windup: f32,
    #[serde(default = "one")]
    pub knockback: f32,
}

/// A flyer's dive: it stops in the air, shows, then goes straight to where they are then,
/// strikes if it touches them and goes on.
#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Swoop {
    pub whom: Vec<Who>,
    pub damage: f32,
    /// It dives from no nearer and no farther.
    pub range: (f64, f64),
    pub windup: f32,
    #[serde(default = "one")]
    pub knockback: f32,
}

/// Something thrown.
#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Shot {
    pub whom: Vec<Who>,
    /// An entity with a `projectile`.
    pub projectile: Identifier,
    pub damage: f32,
    /// Blocks per second.
    pub speed: f64,
    /// How far off it may go, in degrees.
    #[serde(default)]
    pub spread: f32,
    /// Share of the way they move it reckons with, drawn at each shot: 1 aims right where
    /// they will be if they go on.
    #[serde(default = "all")]
    pub lead: (f32, f32),
    pub range: (f64, f64),
    pub every: f32,
    #[serde(default)]
    pub windup: f32,
}

fn one() -> f32 {
    1.0
}

fn all() -> (f32, f32) {
    (1.0, 1.0)
}

fn is_harm(damage: f32) -> bool {
    (0.0..=MAX_DAMAGE).contains(&damage)
}

fn is_push(knockback: f32) -> bool {
    (0.0..=10.0).contains(&knockback)
}

/// From one move to the next, and the time it shows first.
fn is_pace(every: f32, windup: f32) -> bool {
    (0.1..=MAX_SECONDS).contains(&every) && (0.0..=every).contains(&windup)
}

fn is_range((least, most): (f64, f64)) -> bool {
    least >= 0.0 && least < most && (1.0..=MAX_DISTANCE).contains(&most)
}

impl Strike {
    pub(super) fn is_right(&self) -> bool {
        is_harm(self.damage)
            && (0.0..=MAX_DISTANCE).contains(&self.reach)
            && is_pace(self.every, self.windup)
            && is_push(self.knockback)
    }
}

impl Pounce {
    pub(super) fn is_right(&self) -> bool {
        is_harm(self.damage)
            && is_range(self.range)
            && (1.0..=30.0).contains(&self.speed)
            && is_pace(self.every, self.windup)
            && is_push(self.knockback)
    }
}

impl Swoop {
    pub(super) fn is_right(&self) -> bool {
        is_harm(self.damage)
            && is_range(self.range)
            && (0.0..=MAX_SECONDS).contains(&self.windup)
            && is_push(self.knockback)
    }
}

impl Shot {
    pub(super) fn is_right(&self) -> bool {
        is_harm(self.damage)
            && (1.0..=100.0).contains(&self.speed)
            && (0.0..=90.0).contains(&self.spread)
            && 0.0 <= self.lead.0
            && self.lead.0 <= self.lead.1
            && self.lead.1 <= 3.0
            && is_range(self.range)
            && is_pace(self.every, self.windup)
    }
}
