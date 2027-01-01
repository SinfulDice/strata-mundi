use super::abilities::{self, AbilityState, Mobility};
use super::climb;
use super::gait::{Gait, Stature};
use super::swim;
use super::{Aabb, Solids, Terrain};
use crate::content::LiquidMotion;
use crate::shape::Shape;
use glam::{DVec2, DVec3};
use serde::{Deserialize, Serialize};

/// Fixed simulation step: 20 ticks per second.
pub const TICK: f64 = 0.05;
pub const WIDTH: f64 = Stature::PLAYER.width;
pub const HEIGHT: f64 = Stature::PLAYER.height;
pub const EYE_HEIGHT: f64 = Stature::PLAYER.eyes;
const TERMINAL_SPEED: f64 = 78.4;
/// No body ever goes faster, whatever a save or a blow says: a tick stays a bounded work.
const MAX_SPEED: f64 = 200.0;
/// Fraction of the gap to the wished velocity closed each tick, falling and flying.
const AIR_GRIP: f64 = 0.1;
const FLY_GRIP: f64 = 0.3;
/// Longest move done in one go: thinner than any block, so nothing is ever skipped.
const MAX_SUBSTEP: f64 = 0.4;
/// A carpet never stops anyone, even without the option that climbs half blocks.
const CARPET_HEIGHT: f64 = 1.0 / 16.0;
/// `MovementSettings::speed` beyond this is read as this: armour slows (below 1), and
/// later boots or potions may hasten, but never so much that a body outruns its checks.
pub const MAX_SPEED_FACTOR: f64 = 3.0;

/// What the player wants this tick.
#[derive(Debug, Clone, Copy, Default, PartialEq, Serialize, Deserialize)]
pub struct MoveInput {
    /// x = right, y = forward, length at most 1.
    pub wish: [f32; 2],
    /// Radians, 0 = north (-Z).
    pub yaw: f32,
    /// Radians, positive = up. Not used for moving; kept with the player (saves, aiming).
    pub pitch: f32,
    pub jump: bool,
    pub sneak: bool,
    pub sprint: bool,
    /// Creative: start or stop flying (double jump).
    pub toggle_flight: bool,
    /// Dash pressed (with equipment that dashes).
    #[serde(default)]
    pub dash: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct MovementSettings {
    pub can_fly: bool,
    /// Climb half-block steps without jumping.
    pub step_up: bool,
    /// Jump automatically onto a one-block step when walking into it.
    pub auto_jump: bool,
    /// Multiplies walking, sprinting and sneaking (heavy armour slows), not flying.
    #[serde(default = "full_speed")]
    pub speed: f64,
    /// World option: equipment may give movement abilities.
    #[serde(default = "yes")]
    pub gear_mobility: bool,
    /// What the worn equipment gives (none when `gear_mobility` is off).
    #[serde(default)]
    pub mobility: Mobility,
    /// Off when out of stamina or too hungry (survival gauges): sprinting walks.
    #[serde(default = "yes")]
    pub can_sprint: bool,
    /// Something keeps the body from moving by itself: it only looks around and falls.
    #[serde(default)]
    pub held: bool,
    /// Spectator: always flying, through blocks and liquids.
    #[serde(default)]
    pub no_clip: bool,
}

fn full_speed() -> f64 {
    1.0
}

fn yes() -> bool {
    true
}

impl MovementSettings {
    /// What the body does of `input`: only looking around while it is held.
    pub fn obeyed(&self, input: &MoveInput) -> MoveInput {
        match self.held {
            true => MoveInput {
                yaw: input.yaw,
                pitch: input.pitch,
                ..MoveInput::default()
            },
            false => *input,
        }
    }
}

impl Default for MovementSettings {
    fn default() -> Self {
        Self {
            can_fly: false,
            step_up: true,
            auto_jump: true,
            speed: 1.0,
            gear_mobility: true,
            mobility: Mobility::default(),
            can_sprint: true,
            held: false,
            no_clip: false,
        }
    }
}

/// Position (feet, bottom centre) and motion of a moving body.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct Body {
    pub position: DVec3,
    pub velocity: DVec3,
    pub on_ground: bool,
    pub flying: bool,
    #[serde(default)]
    pub abilities: AbilityState,
    /// Only the player's is saved or sent as a body, so it is never written.
    #[serde(skip)]
    pub stature: Stature,
}

impl Body {
    /// The player's body.
    pub fn at(position: DVec3) -> Self {
        Self::of(Stature::PLAYER, position)
    }

    pub fn of(stature: Stature, position: DVec3) -> Self {
        Self {
            position,
            velocity: DVec3::ZERO,
            on_ground: false,
            flying: false,
            abilities: AbilityState::default(),
            stature,
        }
    }

    pub fn aabb(&self) -> Aabb {
        Aabb::standing(self.position, self.stature.width, self.stature.height)
    }
}

/// Advances the player's `body` by one tick. Flying ignores liquids.
pub fn step(
    body: &mut Body,
    input: &MoveInput,
    settings: &MovementSettings,
    terrain: &impl Terrain,
) {
    step_with(body, input, settings, &Gait::PLAYER, terrain);
}

/// `step` for a body that goes at the speeds of `gait`.
pub fn step_with(
    body: &mut Body,
    input: &MoveInput,
    settings: &MovementSettings,
    gait: &Gait,
    terrain: &impl Terrain,
) {
    body.velocity = bounded(body.velocity);
    let input = &settings.obeyed(input);
    if input.toggle_flight && settings.can_fly {
        body.flying = !body.flying;
    }
    if !settings.can_fly {
        body.flying = false;
    }
    if settings.no_clip {
        body.flying = true;
    }
    let solid = |x, y, z| match settings.no_clip {
        true => Shape::Empty,
        false => terrain.shape(x, y, z),
    };
    let liquid = if body.flying {
        None
    } else {
        swim::immersion(body, terrain)
    };
    let wish = wished_velocity(body, input, (settings.can_sprint, gait), liquid);
    let wish = if body.flying {
        wish
    } else {
        wish * settings.speed.clamp(0.0, MAX_SPEED_FACTOR)
    };
    let walking = liquid.is_none() && !body.flying;
    abilities::begin(body, walking);
    match liquid {
        Some(motion) => {
            let drift = swim::drift(body, motion, terrain);
            if gait.aquatic {
                swim::dive(body, wish + drift, vertical(input) * gait.lift, terrain);
            } else {
                swim::steer(
                    body,
                    wish + drift,
                    if input.jump { gait.buoyancy } else { 0.0 },
                );
            }
        }
        None => steer(body, wish, input, gait),
    }
    if walking {
        abilities::steer(body, input, &settings.mobility, wish);
    }
    let delta = body.velocity * TICK;
    let blocked = move_body(body, delta, input, (settings, gait), &solid);
    match liquid {
        None => {
            fall(body, gait);
            after_dry_move(body, input, (settings, gait), wish, blocked, &solid);
            if walking && !body.flying {
                abilities::climb(body, input, &settings.mobility, wish, &solid);
                if gait.climbs {
                    climb::climb(body, input, wish, terrain, &solid);
                }
            }
        }
        Some(_) if gait.aquatic => {}
        Some(motion) => {
            swim::sink(body, motion);
            if blocked {
                swim::climb_out(body, wish, &solid);
            }
        }
    }
    abilities::end(body, input);
}

/// A velocity a body may have.
pub fn bounded(velocity: DVec3) -> DVec3 {
    if velocity.is_finite() {
        velocity.clamp(DVec3::splat(-MAX_SPEED), DVec3::splat(MAX_SPEED))
    } else {
        DVec3::ZERO
    }
}

fn after_dry_move(
    body: &mut Body,
    input: &MoveInput,
    (settings, gait): (&MovementSettings, &Gait),
    wish: DVec2,
    blocked: bool,
    solid: &impl Solids,
) {
    let may_jump = settings.auto_jump && body.on_ground && !body.flying && !input.sneak;
    if blocked && may_jump && faces_one_block_step(body, wish, solid) {
        body.velocity.y = gait.jump;
    }
    if body.flying && body.on_ground && !settings.no_clip {
        body.flying = false;
    }
}

impl Body {
    /// Where the eyes are, for the camera and for aiming.
    pub fn eyes(&self) -> DVec3 {
        self.position + DVec3::Y * self.stature.eyes
    }
}

fn wished_velocity(
    body: &Body,
    input: &MoveInput,
    (can_sprint, gait): (bool, &Gait),
    liquid: Option<LiquidMotion>,
) -> DVec2 {
    let sprint = input.sprint && (can_sprint || body.flying);
    let speed = match (body.flying, sprint, input.sneak) {
        (true, true, _) => gait.fly_fast,
        (true, false, _) => gait.fly,
        (false, _, true) => gait.sneak,
        (false, true, false) => gait.sprint,
        (false, false, false) => gait.walk,
    };
    let speed = match liquid {
        Some(_) if gait.aquatic => gait.swim,
        Some(motion) => gait.swim * motion.speed,
        None => speed,
    };
    let (sin, cos) = f64::from(input.yaw).sin_cos();
    let forward = DVec2::new(sin, -cos);
    let right = DVec2::new(cos, sin);
    let wish = DVec2::new(f64::from(input.wish[0]), f64::from(input.wish[1])).clamp_length_max(1.0);
    (right * wish.x + forward * wish.y) * speed
}

/// Up with jump, down with sneak.
fn vertical(input: &MoveInput) -> f64 {
    f64::from(u8::from(input.jump)) - f64::from(u8::from(input.sneak))
}

fn steer(body: &mut Body, wish: DVec2, input: &MoveInput, gait: &Gait) {
    let grip = match (body.flying, body.on_ground) {
        (true, _) => FLY_GRIP,
        (false, true) => gait.grip,
        (false, false) => AIR_GRIP,
    };
    body.velocity.x += (wish.x - body.velocity.x) * grip;
    body.velocity.z += (wish.y - body.velocity.z) * grip;
    if body.flying {
        body.velocity.y += (vertical(input) * gait.lift - body.velocity.y) * FLY_GRIP * 2.0;
        return;
    }
    if input.jump && body.on_ground {
        body.velocity.y = gait.jump;
    }
}

/// Applied after moving, so a jump starts at full speed (Minecraft's order).
fn fall(body: &mut Body, gait: &Gait) {
    if !body.flying {
        body.velocity.y = (body.velocity.y - gait.gravity * TICK).max(-TERMINAL_SPEED);
    }
}

/// Moves in sub-steps, axis by axis; returns whether a wall stopped horizontal motion.
fn move_body(
    body: &mut Body,
    delta: DVec3,
    input: &MoveInput,
    (settings, gait): (&MovementSettings, &Gait),
    solid: &impl Solids,
) -> bool {
    let steps = (delta.length() / MAX_SUBSTEP).ceil().max(1.0);
    let part = delta / steps;
    let mut blocked = false;
    let step = if settings.step_up {
        gait.step
    } else {
        CARPET_HEIGHT
    };
    body.on_ground = false;
    for _ in 0..steps as u32 {
        let fell = move_axis(body, 1, part.y, solid);
        if fell != part.y {
            body.on_ground |= part.y < 0.0;
            body.velocity.y = 0.0;
        }
        let edge_guard = gait.careful && input.sneak && !body.flying && body.on_ground;
        for axis in [0, 2] {
            if edge_guard && !keeps_footing(body, axis, part[axis], solid) {
                body.velocity[axis] = 0.0;
                continue;
            }
            let wanted = part[axis];
            let moved = move_axis(body, axis, wanted, solid);
            if moved != wanted && !try_step_up(body, axis, wanted - moved, step, solid) {
                body.velocity[axis] = 0.0;
                blocked = true;
            }
        }
    }
    blocked
}

fn move_axis(body: &mut Body, axis: usize, distance: f64, solid: &impl Solids) -> f64 {
    let moved = body.aabb().sweep(axis, distance, solid);
    body.position[axis] += moved;
    moved
}

/// Sneaking never walks off an edge: refuse a move that leaves nothing underfoot.
fn keeps_footing(body: &Body, axis: usize, distance: f64, solid: &impl Solids) -> bool {
    let mut offset = DVec3::ZERO;
    offset[axis] = distance;
    body.aabb().translated(offset).supported(0.6, solid)
}

/// Auto-jump only climbs single blocks: something in the way at foot level, free space
/// one block higher (never against a wall).
fn faces_one_block_step(body: &Body, wish: DVec2, solid: &impl Solids) -> bool {
    let ahead = wish.normalize_or_zero() * 0.3;
    let probe = body.aabb().translated(DVec3::new(ahead.x, 0.0, ahead.y));
    probe.collides(solid) && !probe.translated(DVec3::Y * 1.0).collides(solid)
}

/// Half-block steps: lift, retry the blocked part, settle back down.
fn try_step_up(
    body: &mut Body,
    axis: usize,
    remaining: f64,
    height: f64,
    solid: &impl Solids,
) -> bool {
    if !body.on_ground || body.flying {
        return false;
    }
    let saved = body.position;
    let lifted = move_axis(body, 1, height, solid);
    let moved = move_axis(body, axis, remaining, solid);
    if moved.abs() < remaining.abs() * 0.5 {
        body.position = saved;
        return false;
    }
    move_axis(body, 1, -lifted, solid);
    true
}

#[cfg(test)]
#[path = "body_tests.rs"]
mod tests;
