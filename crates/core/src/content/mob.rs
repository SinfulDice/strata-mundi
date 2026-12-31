//! What makes an entity type a living creature (`mob` in `entities/<name>.ron`): how it
//! moves, what it withstands, what it leaves. Speeds in blocks per second.

use super::mob_path::PathDef;
use crate::blast::Blast;
use crate::pack::PackError;
use crate::physics::{Gait, Stature, TICK, jump_speed};
use serde::Deserialize;
use std::path::Path;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default, Deserialize)]
pub enum Movement {
    /// Walks, and keeps afloat or sinks.
    #[default]
    Land,
    /// Swims in every direction, helpless on the ground.
    Water,
    /// Flies, and walks once landed.
    Air,
}

/// What it needs around its head.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Deserialize)]
pub enum Breathes {
    #[default]
    Air,
    Water,
    /// Never runs out of breath.
    Anything,
}

/// What swells until it bursts (`Swell` in its mind).
#[derive(Debug, Clone, Copy, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Bursts {
    /// Seconds it takes.
    pub fuse: f32,
    /// How much larger it looks when full, over its size.
    pub swells: f32,
    pub blast: Blast,
}

impl Bursts {
    fn is_right(&self) -> bool {
        (0.5..=60.0).contains(&self.fuse)
            && (0.0..=4.0).contains(&self.swells)
            && self.blast.is_right()
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Deserialize)]
#[serde(rename = "Mob", deny_unknown_fields)]
pub struct MobDef {
    #[serde(default)]
    pub movement: Movement,
    pub health: f32,
    /// Height of the eyes above the feet, in blocks.
    pub eyes: f64,
    pub walk: f64,
    /// Fleeing or chasing.
    pub run: f64,
    /// In a liquid. Swimmers really go that fast; others are slowed by the liquid, like the
    /// player (4.317).
    #[serde(default = "swim")]
    pub swim: f64,
    /// Flyers only.
    #[serde(default)]
    pub fly: f64,
    /// Flyers in a hurry; as they fly if left out.
    #[serde(default)]
    pub dive: Option<f64>,
    /// Share of the gap to the wished speed closed each tick on the ground, 0 to 1.
    #[serde(default = "acceleration")]
    pub acceleration: f64,
    /// Degrees its body turns by in a tick.
    #[serde(default = "turn")]
    pub turn: f32,
    /// Height climbed without jumping, in blocks.
    #[serde(default = "step")]
    pub step: f64,
    /// Height of its jumps, in blocks.
    #[serde(default = "jump")]
    pub jump: f64,
    /// Height of the hops it goes by, in blocks; without it, it walks.
    #[serde(default)]
    pub hops: Option<f64>,
    /// Falls no faster than this, beating its wings.
    #[serde(default)]
    pub glides: Option<f64>,
    /// Share of the usual gravity.
    #[serde(default = "one")]
    pub gravity: f64,
    /// Multiplies the damage of falls; 0 for none.
    #[serde(default = "one_f32")]
    pub fall_damage: f32,
    #[serde(default)]
    pub breathes: Breathes,
    /// Seconds it holds its breath.
    #[serde(default = "breath")]
    pub breath: f32,
    /// Land creatures: keeps its head above the water by itself.
    #[serde(default = "yes")]
    pub floats: bool,
    /// Share of the pushes it ignores (blows, crowds), 0 to 1.
    #[serde(default)]
    pub knockback_resistance: f64,
    /// Share of the usual distance from which others see and hear it, 0 to 1.
    #[serde(default = "one")]
    pub noticed: f64,
    /// Experience left to who killed it: least and most points.
    #[serde(default)]
    pub xp: (u32, u32),
    /// A danger to players: nobody sleeps next to it.
    #[serde(default)]
    pub hostile: bool,
    /// The sun sets it on fire, under the open sky with a bare head.
    #[serde(default)]
    pub burns: bool,
    #[serde(default)]
    pub bursts: Option<Bursts>,
    /// What it minds on its way.
    #[serde(default)]
    pub path: PathDef,
}

fn swim() -> f64 {
    Gait::PLAYER.swim
}

fn acceleration() -> f64 {
    0.4
}

fn turn() -> f32 {
    20.0
}

fn step() -> f64 {
    0.6
}

fn jump() -> f64 {
    1.25
}

fn one() -> f64 {
    1.0
}

fn one_f32() -> f32 {
    1.0
}

fn breath() -> f32 {
    15.0
}

fn yes() -> bool {
    true
}

const MAX_SPEED: f64 = 40.0;
const MAX_XP: u32 = 100_000;

impl MobDef {
    pub fn stature(&self, (width, height): (f64, f64)) -> Stature {
        Stature {
            width,
            height,
            eyes: self.eyes,
        }
    }

    /// Its speeds in the shared physics.
    pub fn gait(&self) -> Gait {
        let gravity = Gait::PLAYER.gravity * self.gravity;
        Gait {
            walk: self.walk,
            sprint: self.run,
            sneak: self.walk,
            fly: self.fly,
            fly_fast: self.dive.unwrap_or(self.fly),
            lift: match self.movement {
                Movement::Water => self.swim,
                _ => self.fly,
            },
            swim: self.swim,
            aquatic: self.movement == Movement::Water,
            buoyancy: 1.0,
            // Its `sneak` only ever goes down.
            careful: false,
            climbs: true,
            grip: self.acceleration,
            gravity,
            jump: jump_speed(self.jump, gravity),
            step: self.step,
        }
    }

    /// Ticks it holds its breath.
    pub fn breath_ticks(&self) -> u32 {
        (f64::from(self.breath) / TICK) as u32
    }

    /// What a pack wrote wrong, if anything.
    fn mistake(&self, height: f64) -> Option<&'static str> {
        let within = |value: f64, least: f64, most: f64| (least..=most).contains(&value);
        let dive = self.dive.unwrap_or(self.fly);
        let speeds = [self.walk, self.run, self.swim, self.fly, dive];
        let rules = [
            (
                (1.0..=100_000.0).contains(&self.health),
                "health between 1 and 100000",
            ),
            (within(self.eyes, 0.0, height), "eyes within its height"),
            (
                speeds.iter().all(|&s| within(s, 0.0, MAX_SPEED)),
                "speeds between 0 and 40",
            ),
            (
                (self.movement == Movement::Air) == (self.fly > 0.0),
                "`fly` above 0 for those who move in the Air, and only them",
            ),
            (
                within(self.acceleration, 0.01, 1.0),
                "acceleration between 0.01 and 1",
            ),
            (
                (1.0..=180.0).contains(&self.turn),
                "turn between 1 and 180 degrees",
            ),
            (within(self.step, 0.0, 2.0), "step between 0 and 2"),
            (within(self.jump, 0.0, 10.0), "jump between 0 and 10"),
            (
                self.hops.is_none_or(|hops| within(hops, 0.1, 10.0)),
                "hops between 0.1 and 10",
            ),
            (
                self.glides.is_none_or(|glides| within(glides, 0.1, 40.0)),
                "glides between 0.1 and 40",
            ),
            (
                within(self.gravity, 0.05, 2.0),
                "gravity between 0.05 and 2",
            ),
            (
                (0.0..=10.0).contains(&self.fall_damage),
                "fall_damage between 0 and 10",
            ),
            (
                (0.0..=3600.0).contains(&self.breath),
                "breath between 0 and 3600 seconds",
            ),
            (
                within(self.knockback_resistance, 0.0, 1.0),
                "knockback_resistance between 0 and 1",
            ),
            (within(self.noticed, 0.0, 1.0), "noticed between 0 and 1"),
            (
                self.xp.0 <= self.xp.1 && self.xp.1 <= MAX_XP,
                "xp from the least to the most, up to 100000",
            ),
            (
                self.bursts.is_none_or(|bursts| bursts.is_right()),
                "bursts: fuse from 0.5 to 60 seconds, swells from 0 to 4; blast: power from 0 \
                 to 12, reach from 0.5 to 32, damage up to 1000, push up to 10",
            ),
            (
                self.path.is_right(),
                "path: water from 1 to 100, fall from 0 to 64 blocks, other costs from 0 to 100",
            ),
        ];
        (rules.into_iter()).find_map(|(right, rule)| (!right).then_some(rule))
    }

    pub(super) fn checked(
        self,
        height: f64,
        source: &Path,
        errors: &mut Vec<PackError>,
    ) -> Option<Self> {
        let Some(mistake) = self.mistake(height) else {
            return Some(self);
        };
        errors.push(PackError::invalid(source, format!("mob: {mistake}")));
        None
    }
}

#[cfg(test)]
#[path = "mob_tests.rs"]
mod tests;
