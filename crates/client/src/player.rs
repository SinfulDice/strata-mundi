//! The local player, predicted with the same physics as the server: the client moves at
//! once, the server answers with the authoritative state, and inputs it has not applied
//! yet are replayed on top of it, each on the terrain the server had for it. Rendering
//! interpolates between the last two ticks; a small correction fades out instead of
//! jumping.

use crate::entities::shortest_turn;
use glam::DVec3;
use std::collections::VecDeque;
use strata_core::physics::{
    Body, EYE_HEIGHT, Handling, MoveInput, MovementSettings, Ride, TICK, Terrain, step, step_ride,
};

/// Two jump presses closer than this toggle flight (creative), like Minecraft.
const DOUBLE_TAP_SECONDS: f64 = 0.3;
/// Unacknowledged inputs kept for replay; beyond that the server is far behind anyway.
const MAX_PENDING: usize = 64;
/// Corrections shorter than this (blocks) fade out; longer ones are teleports.
const SNAP_DISTANCE: f64 = 2.0;
/// Time constant of the fading (seconds).
const SMOOTHING_SECONDS: f64 = 0.1;

/// The mount under the player, at the last two ticks.
struct Mount {
    handling: Handling,
    ride: Ride,
    previous: Ride,
}

pub struct LocalPlayer {
    pub body: Body,
    previous: Body,
    pub movement: MovementSettings,
    sequence: u32,
    pending: VecDeque<(u32, MoveInput)>,
    since_tick: f64,
    since_jump_press: f64,
    jump_was_held: bool,
    /// A double tap waiting for the next tick (frames usually outnumber ticks).
    toggle_pending: bool,
    /// A dash press waiting for the next tick.
    dash_pending: bool,
    /// Sitting in a boat or on a chair: the server moves the body, inputs only steer.
    pub riding: bool,
    /// The creature they ride: foreseen in their place.
    mount: Option<Mount>,
    /// Drawn offset left by a small correction, fading to zero.
    smoothing: DVec3,
}

impl LocalPlayer {
    pub fn new(body: Body, movement: MovementSettings) -> Self {
        Self {
            body,
            previous: body,
            movement,
            sequence: 0,
            pending: VecDeque::new(),
            since_tick: 0.0,
            since_jump_press: f64::INFINITY,
            jump_was_held: false,
            toggle_pending: false,
            dash_pending: false,
            riding: false,
            mount: None,
            smoothing: DVec3::ZERO,
        }
    }

    /// The sequence of the last input sent.
    pub fn last_input(&self) -> u32 {
        self.sequence
    }

    /// Runs the fixed ticks due after `dt` seconds; returns the inputs to send.
    pub fn advance(
        &mut self,
        dt: f64,
        mut input: MoveInput,
        terrain: &impl Terrain,
    ) -> Vec<(u32, MoveInput)> {
        self.since_tick += dt.min(0.25);
        self.since_jump_press += dt;
        self.smoothing *= (-dt / SMOOTHING_SECONDS).exp();
        if input.jump && !self.jump_was_held {
            let double_tap = self.since_jump_press < DOUBLE_TAP_SECONDS;
            self.toggle_pending |= double_tap;
            self.since_jump_press = if double_tap { f64::INFINITY } else { 0.0 };
        }
        self.jump_was_held = input.jump;
        self.dash_pending |= input.dash;
        let mut sent = Vec::new();
        while self.since_tick >= TICK {
            self.since_tick -= TICK;
            self.sequence = self.sequence.wrapping_add(1);
            input.toggle_flight = std::mem::take(&mut self.toggle_pending);
            input.dash = std::mem::take(&mut self.dash_pending);
            self.previous = self.body;
            if let Some(mount) = &mut self.mount {
                mount.previous = mount.ride;
                step_ride(&mut mount.ride, &input, &mount.handling, terrain);
                self.body.position = mount.ride.seat(&mount.handling);
                self.body.velocity = mount.ride.body.velocity;
            } else if !self.riding {
                step(&mut self.body, &input, &self.movement, terrain);
            }
            self.pending.push_back((self.sequence, input));
            if self.pending.len() > MAX_PENDING {
                self.pending.pop_front();
            }
            sent.push((self.sequence, input));
        }
        sent
    }

    /// Server state after input `sequence`: adopt it and replay the newer inputs, each on
    /// `terrain_at(input)`.
    pub fn reconcile<T: Terrain>(
        &mut self,
        sequence: u32,
        (server, ride): (Body, Option<Ride>),
        terrain_at: impl Fn(u32) -> T,
    ) {
        while self
            .pending
            .front()
            .is_some_and(|(s, _)| s.wrapping_sub(sequence) as i32 <= 0)
        {
            self.pending.pop_front();
        }
        let mut body = server;
        if let (Some(mount), Some(mut ride)) = (&mut self.mount, ride) {
            for (input_sequence, input) in &self.pending {
                let terrain = terrain_at(*input_sequence);
                step_ride(&mut ride, input, &mount.handling, &terrain);
            }
            body.position = ride.seat(&mount.handling);
            body.velocity = ride.body.velocity;
            mount.ride = ride;
            self.correct(body);
            return;
        }
        for (input_sequence, input) in self.pending.iter().filter(|_| !self.riding) {
            step(
                &mut body,
                input,
                &self.movement,
                &terrain_at(*input_sequence),
            );
        }
        self.correct(body);
    }

    /// Gets on a creature, or off (`None`).
    pub fn ride(&mut self, mount: Option<(Handling, Ride)>) {
        self.mount = mount.map(|(handling, ride)| Mount {
            handling,
            ride,
            previous: ride,
        });
        if let Some(mount) = &self.mount {
            self.body.position = mount.ride.seat(&mount.handling);
            self.previous = self.body;
        }
    }

    /// Where the feet of their mount are drawn, and where it faces.
    pub fn mount_place(&self) -> Option<(DVec3, f32)> {
        let mount = self.mount.as_ref()?;
        let (from, to) = (mount.previous.yaw, mount.ride.yaw);
        let alpha = (self.since_tick / TICK).clamp(0.0, 1.0) as f32;
        let feet = self.feet() - DVec3::Y * mount.handling.seat;
        Some((feet, from + shortest_turn(from, to) * alpha))
    }

    pub fn is_mounted(&self) -> bool {
        self.mount.is_some()
    }

    /// How charged the jump of their mount is, 0 to 1, while it is held.
    pub fn jump_charge(&self) -> Option<f32> {
        let mount = self.mount.as_ref()?;
        (mount.ride.charge > 0).then(|| mount.handling.share(mount.ride.charge))
    }

    /// Takes the replayed body; a small gap is drawn away gradually, a large one at once.
    fn correct(&mut self, body: Body) {
        let shift = body.position - self.body.position;
        let error = shift.length();
        if error > 1e-3 {
            tracing::debug!(error, "prediction corrected");
            if error < SNAP_DISTANCE {
                self.previous.position += shift;
                self.smoothing -= shift;
            } else {
                self.previous = body;
                self.smoothing = DVec3::ZERO;
            }
        }
        self.body = body;
    }

    /// Eye position between the last two ticks, for smooth rendering at any frame rate.
    pub fn eyes(&self) -> DVec3 {
        let alpha = (self.since_tick / TICK).clamp(0.0, 1.0);
        self.previous.eyes().lerp(self.body.eyes(), alpha) + self.smoothing
    }

    /// `eyes`, on the ground.
    pub fn feet(&self) -> DVec3 {
        self.eyes() - DVec3::Y * EYE_HEIGHT
    }
}

#[cfg(test)]
#[allow(clippy::unwrap_used)]
#[path = "player_tests.rs"]
mod tests;
