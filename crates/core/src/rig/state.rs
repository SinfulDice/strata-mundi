//! Where a creature is in its animations. Everything eases towards what the game asks, so
//! a pose never jumps.

use super::motion::{Clip, Motion};
use std::f32::consts::{PI, TAU};

/// Fastest a creature is animated, in blocks per second.
const MAX_SPEED: f32 = 100.0;
/// Part of a one-shot clip spent easing in, and out.
const EASE: f32 = 0.25;
/// Longest step, in seconds: a frozen game does not spin legs.
const MAX_STEP: f32 = 0.25;
/// Clips playing at once: each, and the previous attack and hurt fading out.
pub(super) const PLAYING: usize = 10;

/// What the game asks this frame.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct AnimationInput {
    /// Blocks per second along the way it faces, negative backwards. Divide it by the
    /// scale of the creature (a small one takes more steps).
    pub speed: f32,
    /// Radians relative to the body: yaw positive to the right, pitch positive up.
    pub look_yaw: f32,
    pub look_pitch: f32,
    pub airborne: bool,
    pub resting: bool,
    pub dead: bool,
}

/// One creature's animation, kept from frame to frame.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct AnimationState {
    speed: f32,
    /// Seconds and strides since the start.
    clock: f64,
    gait: f64,
    look_yaw: f32,
    look_pitch: f32,
    air: f32,
    rest: f32,
    death: f32,
    attack: Action,
    hurt: Action,
}

/// A clip in play: which, how much of it (0 to 1), and how many cycles in.
#[derive(Debug, Clone, Copy)]
pub(super) struct Playing {
    pub clip: Clip,
    pub weight: f32,
    pub cycles: f64,
}

#[derive(Debug, Clone, Copy, PartialEq)]
struct Shot {
    /// Part played, 1 once over.
    progress: f32,
    weight: f32,
}

const OVER: Shot = Shot {
    progress: 1.0,
    weight: 0.0,
};

/// A clip played once; started again before its end, the first fades under the second.
#[derive(Debug, Clone, Copy, PartialEq)]
struct Action {
    current: Shot,
    fading: Shot,
}

impl AnimationState {
    /// `seed` (the entity's number) keeps a herd from breathing in step.
    pub fn new(seed: u32) -> Self {
        let start = f64::from(seed.wrapping_mul(0x9E37_79B9) >> 16) / 256.0;
        let action = Action {
            current: OVER,
            fading: OVER,
        };
        Self {
            speed: 0.0,
            clock: start,
            gait: 0.0,
            look_yaw: 0.0,
            look_pitch: 0.0,
            air: 0.0,
            rest: 0.0,
            death: 0.0,
            attack: action,
            hurt: action,
        }
    }

    pub fn attack(&mut self) {
        self.attack.start();
    }

    pub fn hurt(&mut self) {
        self.hurt.start();
    }

    /// The death animation has reached its end.
    pub fn is_death_over(&self) -> bool {
        self.death >= 1.0
    }

    /// Moves on by `seconds`.
    pub fn advance(&mut self, motion: &Motion, input: &AnimationInput, seconds: f32) {
        let dt = finite(seconds).clamp(0.0, MAX_STEP);
        let blend = motion.blend.max(0.01);
        let near = 1.0 - (-3.0 * dt / blend).exp();
        let ease = |value: &mut f32, target: f32| *value += (target - *value) * near;
        ease(
            &mut self.speed,
            finite(input.speed).clamp(-MAX_SPEED, MAX_SPEED),
        );
        ease(&mut self.look_yaw, wrapped(finite(input.look_yaw)));
        ease(
            &mut self.look_pitch,
            finite(input.look_pitch).clamp(-PI, PI),
        );
        self.clock += f64::from(dt);
        let (_, run) = self.gaits(motion);
        let stride = lerp(
            motion.clip(Clip::Walk).length,
            motion.clip(Clip::Run).length,
            run,
        );
        if stride > 0.0 {
            self.gait += f64::from(self.speed * dt / stride);
        }
        toward(&mut self.air, input.airborne, dt / blend);
        toward(&mut self.rest, input.resting, dt / blend);
        let dying = motion.clip(Clip::Death).length.max(0.01);
        toward(&mut self.death, input.dead, dt / dying);
        self.attack
            .advance(dt, motion.clip(Clip::Attack).length, blend);
        self.hurt.advance(dt, motion.clip(Clip::Hurt).length, blend);
    }

    /// How much it moves, and how much of that is running (0 to 1).
    fn gaits(&self, motion: &Motion) -> (f32, f32) {
        let speed = self.speed.abs();
        let (walk, run) = (motion.walk_speed, motion.run_speed);
        if run <= walk || walk <= 0.0 {
            return (0.0, 0.0);
        }
        let part = |value: f32| value.clamp(0.0, 1.0);
        (part(speed / walk), part((speed - walk) / (run - walk)))
    }

    /// Yaw and pitch of the look; the dead look nowhere.
    pub(super) fn look(&self) -> (f32, f32) {
        let alive = 1.0 - smooth(self.death);
        (self.look_yaw * alive, self.look_pitch * alive)
    }

    pub(super) fn playing(&self, motion: &Motion) -> [Playing; PLAYING] {
        let (moving, running) = self.gaits(motion);
        let (air, rest, death) = (smooth(self.air), smooth(self.rest), smooth(self.death));
        let alive = 1.0 - death;
        let awake = alive * (1.0 - rest);
        let ground = awake * (1.0 - air);
        let timed = |clip: Clip| self.clock / f64::from(motion.clip(clip).length.max(0.01));
        let play = |clip, weight, cycles| Playing {
            clip,
            weight,
            cycles,
        };
        let shot = |clip, shot: Shot| {
            let weight = shot.weight * shot.envelope() * alive;
            play(clip, weight, f64::from(shot.progress))
        };
        [
            play(Clip::Idle, ground * (1.0 - moving), timed(Clip::Idle)),
            play(Clip::Walk, ground * moving * (1.0 - running), self.gait),
            play(Clip::Run, ground * moving * running, self.gait),
            play(Clip::Air, awake * air, timed(Clip::Air)),
            play(Clip::Rest, alive * rest, timed(Clip::Rest)),
            shot(Clip::Attack, self.attack.current),
            shot(Clip::Attack, self.attack.fading),
            shot(Clip::Hurt, self.hurt.current),
            shot(Clip::Hurt, self.hurt.fading),
            play(Clip::Death, death, f64::from(self.death)),
        ]
    }
}

impl Shot {
    fn envelope(&self) -> f32 {
        smooth(self.progress.min(1.0 - self.progress) / EASE)
    }
}

impl Action {
    /// Ignored while an earlier one still fades, which would have to vanish at once.
    fn start(&mut self) {
        if self.fading.weight > 0.0 {
            return;
        }
        if self.current.progress < 1.0 {
            self.fading = self.current;
        }
        self.current = Shot {
            progress: 0.0,
            weight: 1.0,
        };
    }

    fn advance(&mut self, dt: f32, length: f32, blend: f32) {
        for shot in [&mut self.current, &mut self.fading] {
            shot.progress = (shot.progress + dt / length.max(0.01)).min(1.0);
        }
        self.fading.weight = match self.fading.progress < 1.0 {
            true => (self.fading.weight - dt / blend).max(0.0),
            false => 0.0,
        };
    }
}

/// Most weight a blow has while the one before it fades under it.
pub(super) fn overlap(length: f32, blend: f32) -> f32 {
    const STEPS: u32 = 64;
    let step = blend / STEPS as f32;
    let weight = |i: u32| {
        let (start, end) = (i as f32 * step, (i + 1) as f32 * step);
        // Both at their most within the step.
        1.0 - start / blend + smooth(end / (length * EASE))
    };
    (0..STEPS).map(weight).fold(1.0, f32::max)
}

fn toward(value: &mut f32, on: bool, step: f32) {
    let step = if on { step } else { -step };
    *value = (*value + step).clamp(0.0, 1.0);
}

fn finite(value: f32) -> f32 {
    if value.is_finite() { value } else { 0.0 }
}

/// Between half a turn left and half a turn right.
fn wrapped(angle: f32) -> f32 {
    (angle + PI).rem_euclid(TAU) - PI
}

fn smooth(value: f32) -> f32 {
    let t = value.clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

fn lerp(from: f32, to: f32, part: f32) -> f32 {
    from + (to - from) * part
}
