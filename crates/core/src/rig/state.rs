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
/// Clips playing at once: each, and the previous blows fading out.
pub(super) const PLAYING: usize = 20;

/// What carries a creature: one at a time.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Stance {
    #[default]
    Ground,
    Air,
    Swim,
    Climb,
    /// Sitting.
    Rest,
    /// On the ground, asleep.
    Lie,
    /// On the back of a mount.
    Ride,
}

/// What the game asks this frame.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct AnimationInput {
    /// Blocks per second along the way it faces, negative backwards. Divide it by the
    /// scale of the creature (a small one takes more steps).
    pub speed: f32,
    /// Radians relative to the body: yaw positive to the right, pitch positive up.
    pub look_yaw: f32,
    pub look_pitch: f32,
    pub stance: Stance,
    /// Blocks per second upwards, for climbing.
    pub rise: f32,
    pub sneaking: bool,
    pub working: bool,
    pub consuming: bool,
    /// A bow.
    pub drawing: bool,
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
    /// Cycles of climbing.
    ascent: f64,
    air: f32,
    swim: f32,
    climb: f32,
    rest: f32,
    ride: f32,
    lie: f32,
    death: f32,
    sneak: Layer,
    work: Layer,
    consume: Layer,
    draw: Layer,
    attack: Action,
    hurt: Action,
    swap: Action,
}

/// A clip in play: which, how much of it (0 to 1), and how many cycles in.
#[derive(Debug, Clone, Copy)]
pub(super) struct Playing {
    pub clip: Clip,
    pub weight: f32,
    pub cycles: f64,
}

/// A clip going round and round over the others while it is asked for.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
struct Layer {
    weight: f32,
    cycles: f64,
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
            ascent: 0.0,
            air: 0.0,
            swim: 0.0,
            climb: 0.0,
            rest: 0.0,
            ride: 0.0,
            lie: 0.0,
            death: 0.0,
            sneak: Layer::default(),
            work: Layer::default(),
            consume: Layer::default(),
            draw: Layer::default(),
            attack: action,
            hurt: action,
            swap: action,
        }
    }

    pub fn attack(&mut self) {
        self.attack.start();
    }

    pub fn hurt(&mut self) {
        self.hurt.start();
    }

    pub fn swap(&mut self) {
        self.swap.start();
    }

    /// Part of the last swap played, 1 once over.
    pub fn swapped(&self) -> f32 {
        self.swap.current.progress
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
        let climbed = finite(input.rise).clamp(-MAX_SPEED, MAX_SPEED) * dt;
        self.ascent += f64::from(climbed / motion.clip(Clip::Climb).length.max(0.01));
        for (stance, weight) in [
            (Stance::Air, &mut self.air),
            (Stance::Swim, &mut self.swim),
            (Stance::Climb, &mut self.climb),
            (Stance::Rest, &mut self.rest),
            (Stance::Lie, &mut self.lie),
            (Stance::Ride, &mut self.ride),
        ] {
            toward(weight, input.stance == stance, dt / blend);
        }
        for (clip, on, layer) in [
            (Clip::Sneak, input.sneaking, &mut self.sneak),
            (Clip::Work, input.working, &mut self.work),
            (Clip::Consume, input.consuming, &mut self.consume),
            (Clip::Draw, input.drawing, &mut self.draw),
        ] {
            layer.advance(on, dt, motion.clip(clip).length, blend);
        }
        let dying = motion.clip(Clip::Death).length.max(0.01);
        toward(&mut self.death, input.dead, dt / dying);
        self.attack
            .advance(dt, motion.clip(Clip::Attack).length, blend);
        self.hurt.advance(dt, motion.clip(Clip::Hurt).length, blend);
        self.swap.advance(dt, motion.clip(Clip::Swap).length, blend);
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
        let death = smooth(self.death);
        let alive = 1.0 - death;
        // Each takes its part of what the ones before it leave.
        let mut left = alive;
        let mut take = |part: f32| {
            let taken = left * smooth(part);
            left -= taken;
            taken
        };
        let lie = take(self.lie);
        let ride = take(self.ride);
        let (rest, climb) = (take(self.rest), take(self.climb));
        let (swim, air) = (take(self.swim), take(self.air));
        let ground = left;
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
        let layer = |clip, layer: Layer| play(clip, smooth(layer.weight) * alive, layer.cycles);
        [
            play(Clip::Idle, ground * (1.0 - moving), timed(Clip::Idle)),
            play(Clip::Walk, ground * moving * (1.0 - running), self.gait),
            play(Clip::Run, ground * moving * running, self.gait),
            play(Clip::Air, air, timed(Clip::Air)),
            play(Clip::Swim, swim, timed(Clip::Swim)),
            play(Clip::Climb, climb, self.ascent),
            play(Clip::Rest, rest, timed(Clip::Rest)),
            play(Clip::Lie, lie, timed(Clip::Lie)),
            play(Clip::Ride, ride, timed(Clip::Ride)),
            layer(Clip::Sneak, self.sneak),
            layer(Clip::Work, self.work),
            layer(Clip::Consume, self.consume),
            layer(Clip::Draw, self.draw),
            shot(Clip::Attack, self.attack.current),
            shot(Clip::Attack, self.attack.fading),
            shot(Clip::Hurt, self.hurt.current),
            shot(Clip::Hurt, self.hurt.fading),
            shot(Clip::Swap, self.swap.current),
            shot(Clip::Swap, self.swap.fading),
            play(Clip::Death, death, f64::from(self.death)),
        ]
    }
}

impl Layer {
    fn advance(&mut self, on: bool, dt: f32, length: f32, blend: f32) {
        if self.weight <= 0.0 {
            self.cycles = 0.0;
        }
        toward(&mut self.weight, on, dt / blend);
        self.cycles += f64::from(dt / length.max(0.01));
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
