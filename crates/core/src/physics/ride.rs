//! A creature under a rider: it goes by the player's own inputs, at its own speeds. The
//! same code runs on the server (authoritative) and on the client (prediction). Nothing
//! here knows any species: `mount` in `entities/<name>.ron` says how each one is ridden.

use super::gait::{BUOYANT, Gait, Stature, WATERLINE, jump_speed};
use super::swim::{depth, held_back};
use super::{Body, HEIGHT, MoveInput, MovementSettings, TICK, Terrain, step_with};
use crate::content::MobDef;
use crate::id::Identifier;
use glam::{DVec2, DVec3};
use serde::{Deserialize, Serialize};
use std::f32::consts::{PI, TAU};

/// The share of its best jump that a mere tap gives.
const TAP: f64 = 0.3;

/// `mount` of an entity type that is a creature.
#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(rename = "Mount", deny_unknown_fields)]
pub struct MountDef {
    /// Height of the rider's feet above its own, as if they stood there.
    pub seat: f64,
    /// Its full speed under a rider, in blocks per second; `run` without it.
    #[serde(default)]
    pub speed: Option<f64>,
    /// Height of its best jump, in blocks.
    #[serde(default = "jump")]
    pub jump: f64,
    /// Share of its full speed without sprinting.
    #[serde(default = "trot")]
    pub trot: f64,
    /// Share of its speed sideways and backwards.
    #[serde(default = "aside")]
    pub aside: f64,
    /// Seconds the jump is held for the highest one.
    #[serde(default = "charge")]
    pub charge: f32,
    /// Height it climbs without jumping under a rider.
    #[serde(default = "step")]
    pub step: f64,
    #[serde(default)]
    pub water: Ford,
    /// Where it wears something (`harnesses/`), in the order of its screen.
    #[serde(default)]
    pub places: Vec<Identifier>,
    /// Nobody rides it without something there.
    #[serde(default)]
    pub needs: Option<Identifier>,
}

/// What it does with its rider in deep water.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Deserialize)]
pub enum Ford {
    #[default]
    Swims,
    /// The rider gets off once the water is up to them.
    Throws,
}

fn jump() -> f64 {
    1.25
}

fn trot() -> f64 {
    0.55
}

fn aside() -> f64 {
    0.3
}

fn charge() -> f32 {
    1.0
}

fn step() -> f64 {
    1.0
}

impl MountDef {
    /// Most places it may have.
    pub const PLACES: usize = 4;

    pub(crate) fn mistake(&self) -> Option<&'static str> {
        let share = |value: f64| (0.0..=1.0).contains(&value);
        let rules = [
            (
                (-1.0..=4.0).contains(&self.seat),
                "seat from -1 to 4 blocks",
            ),
            (
                share(self.trot) && share(self.aside),
                "trot and aside from 0 to 1",
            ),
            (
                (0.05..=5.0).contains(&self.charge),
                "charge from 0.05 to 5 seconds",
            ),
            (
                (0.0..=10.0).contains(&self.jump)
                    && self.speed.is_none_or(|s| (0.0..=40.0).contains(&s)),
                "jump from 0 to 10 blocks, speed from 0 to 40 blocks per second",
            ),
            ((0.0..=2.0).contains(&self.step), "step from 0 to 2 blocks"),
            (
                (self.needs.iter()).all(|place| self.places.contains(place)),
                "needs: one of its `places`",
            ),
            (self.places.len() <= Self::PLACES, "4 places at most"),
        ];
        (rules.into_iter()).find_map(|(right, rule)| (!right).then_some(rule))
    }
}

/// How one mount goes, whatever makes it so: told to its rider's client.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct Handling {
    pub stature: Stature,
    pub seat: f64,
    /// Full speed, in blocks per second.
    pub speed: f64,
    pub trot: f64,
    pub aside: f64,
    pub swim: f64,
    /// Height of its best jump, in blocks.
    pub jump: f64,
    /// Ticks of charge that take it there.
    pub charge: u8,
    pub step: f64,
    /// Radians it turns by in a tick.
    pub turn: f32,
    pub grip: f64,
    pub gravity: f64,
    pub floats: bool,
}

impl Handling {
    /// `stature` is that of the creature as it is now.
    pub fn new(mount: &MountDef, mob: &MobDef, stature: Stature) -> Self {
        let gait = mob.gait();
        Self {
            stature,
            seat: mount.seat,
            speed: mount.speed.unwrap_or(mob.run),
            trot: mount.trot,
            aside: mount.aside,
            swim: mob.swim,
            jump: mount.jump,
            charge: (f64::from(mount.charge) / TICK).round().clamp(1.0, 255.0) as u8,
            step: mount.step,
            turn: mob.turn.to_radians(),
            grip: gait.grip,
            gravity: gait.gravity,
            floats: mob.floats,
        }
    }

    /// The box of both together: where the mount goes, there is room for its rider too.
    pub fn room(&self) -> Stature {
        Stature {
            height: self.stature.height.max(self.seat + HEIGHT),
            ..self.stature
        }
    }

    fn gait(&self) -> Gait {
        Gait {
            walk: self.speed * self.trot,
            sprint: self.speed,
            swim: self.swim,
            careful: false,
            climbs: false,
            grip: self.grip,
            gravity: self.gravity,
            step: self.step,
            ..Gait::PLAYER
        }
    }

    /// Height of a jump charged this long.
    pub fn jump_height(&self, charge: u8) -> f64 {
        self.jump * (TAP + (1.0 - TAP) * f64::from(self.share(charge)))
    }

    /// How charged the jump is, 0 to 1.
    pub fn share(&self, charge: u8) -> f32 {
        (f32::from(charge) / f32::from(self.charge.max(1))).min(1.0)
    }
}

/// A mount under its rider.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct Ride {
    pub body: Body,
    pub yaw: f32,
    /// Ticks the jump has been held.
    pub charge: u8,
}

impl Ride {
    pub fn seat(&self, handling: &Handling) -> DVec3 {
        self.body.position + DVec3::Y * handling.seat
    }
}

/// Advances `ride` by one tick: forward, sprint to gallop, and a jump as high as it was
/// held, once let go. It turns to where the rider looks.
pub fn step_ride(ride: &mut Ride, input: &MoveInput, handling: &Handling, terrain: &impl Terrain) {
    ride.body.stature = handling.room();
    let aside = (input.yaw - ride.yaw + PI).rem_euclid(TAU) - PI;
    ride.yaw = (ride.yaw + aside.clamp(-handling.turn, handling.turn)).rem_euclid(TAU);
    let mut gait = handling.gait();
    let mut wish = input.wish.map(f64::from);
    wish[0] *= handling.aside;
    if wish[1] < 0.0 {
        wish[1] *= handling.aside;
    }
    let (sin, cos) = f64::from(ride.yaw).sin_cos();
    let heading = DVec2::new(cos, sin) * wish[0] + DVec2::new(sin, -cos) * wish[1];
    let sunk = sunk(ride, heading, handling, terrain);
    let floats = sunk > 0.0;
    gait.buoyancy = (sunk / (handling.stature.height * BUOYANT)).clamp(0.0, 1.0);
    let leaps = !input.jump && ride.charge > 0 && ride.body.on_ground && !floats;
    if leaps {
        gait.jump = jump_speed(handling.jump_height(ride.charge), handling.gravity);
    }
    ride.charge = match input.jump {
        true => ride.charge.saturating_add(1).min(handling.charge),
        false => 0,
    };
    let moves = MoveInput {
        wish: wish.map(|part| part as f32),
        yaw: ride.yaw,
        jump: leaps || floats,
        sprint: input.sprint,
        ..MoveInput::default()
    };
    let settings = MovementSettings {
        auto_jump: false,
        ..MovementSettings::default()
    };
    step_with(&mut ride.body, &moves, &settings, &gait, terrain);
}

/// How far its waterline is under the surface. Against a bank it rises to climb on it.
fn sunk(ride: &Ride, heading: DVec2, handling: &Handling, terrain: &impl Terrain) -> f64 {
    if !handling.floats {
        return 0.0;
    }
    let line = match held_back(ride.body.velocity, heading) {
        true => 0.0,
        false => handling.stature.eyes * WATERLINE,
    };
    depth(&ride.body, terrain) - line
}

#[cfg(test)]
#[path = "ride_tests.rs"]
mod tests;
