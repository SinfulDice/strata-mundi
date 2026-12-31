//! What one creature on screen remembers: its animation, its last pose, where it looks.

use super::cadence::Refresh;
use crate::entities::shortest_turn;
use crate::models::ModelPose;
use glam::{Affine3A, DVec3};
use strata_core::physics::TICK;
use strata_core::rig::{AnimationInput, AnimationState, Rig, Stance};
use strata_protocol::{EntityAction, NetEntity};

/// Seconds a hurt creature stays red.
const FLASH: f64 = 0.35;
/// Seconds a bow stays drawn at most, if it never shoots.
const DRAWN: f64 = 3.0;
/// Seconds a dead creature lies there once it has fallen.
const LYING: f64 = 0.5;
/// Longest time caught up at once, in seconds: a creature long out of view starts again
/// from about where it was.
const CATCH_UP: f64 = 1.0;
/// `AnimationState::advance` takes no longer steps.
const STEP: f64 = 0.25;
const SCALES: (f32, f32) = (0.05, 20.0);

#[derive(Debug, Clone)]
pub struct Puppet {
    state: AnimationState,
    pose: Vec<Affine3A>,
    gaze: Option<Gaze>,
    posing: Posing,
    /// Its size over that of its model.
    scale: f32,
    /// Its limbs do not move (`AnimationQuality::Off`).
    still: bool,
    /// Seconds since the animation last moved on, and blocks covered forwards and
    /// upwards meanwhile.
    pending: f64,
    covered: f64,
    climbed: f64,
    /// Spreads the creatures over the images: part of a period, 0 to 1.
    phase: f64,
    slot: i64,
    flash: f64,
    /// Seconds a bow stays drawn, at most: until it shoots.
    drawing: f64,
    /// Seconds before a dying creature disappears.
    remaining: Option<f64>,
}

/// What it does for as long as told.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct Posing {
    pub stance: Stance,
    pub sneaking: bool,
    pub working: bool,
    pub consuming: bool,
    pub drawing: bool,
}

/// A look gliding to the last one told, like positions.
#[derive(Debug, Clone, Copy)]
struct Gaze {
    from: [f32; 2],
    to: [f32; 2],
    elapsed: f64,
}

impl Gaze {
    /// Yaw in the world, and pitch.
    fn now(&self) -> [f32; 2] {
        let part = (self.elapsed / TICK).clamp(0.0, 1.0) as f32;
        let [yaw, pitch] = self.from;
        [
            yaw + shortest_turn(yaw, self.to[0]) * part,
            pitch + (self.to[1] - pitch) * part,
        ]
    }
}

impl Puppet {
    pub fn new(id: NetEntity) -> Self {
        let seed = (id.0 ^ (id.0 >> 32)) as u32;
        Self {
            state: AnimationState::new(seed),
            pose: Vec::new(),
            gaze: None,
            posing: Posing::default(),
            scale: 1.0,
            still: false,
            pending: 0.0,
            covered: 0.0,
            climbed: 0.0,
            phase: f64::from(seed.wrapping_mul(0x9E37_79B9)) / f64::from(u32::MAX),
            slot: i64::MIN,
            flash: 0.0,
            drawing: 0.0,
            remaining: None,
        }
    }

    pub fn look(&mut self, yaw: f32, pitch: f32) {
        let to = [yaw, pitch];
        self.gaze = Some(Gaze {
            from: self.gaze.map_or(to, |gaze| gaze.now()),
            to,
            elapsed: 0.0,
        });
    }

    /// Looks there at once: a player known at every image.
    pub fn face(&mut self, yaw: f32, pitch: f32) {
        let to = [yaw, pitch];
        self.gaze = Some(Gaze {
            from: to,
            to,
            elapsed: 0.0,
        });
    }

    /// Young ones are smaller. A size that is not a number is ignored.
    pub fn resize(&mut self, scale: f32) {
        if scale.is_finite() {
            self.scale = scale.clamp(SCALES.0, SCALES.1);
        }
    }

    pub fn scale(&self) -> f32 {
        self.scale
    }

    /// Its rig may have changed: the pose is worked out again, the animation goes on.
    pub fn drop_pose(&mut self) {
        self.pose.clear();
    }

    pub fn hold(&mut self, posing: Posing) {
        self.posing = posing;
    }

    /// Something else goes in its hand (`swapped`: how far that is, 0 to 1).
    pub fn swap(&mut self) {
        self.state.swap();
    }

    pub fn swapped(&self) -> f32 {
        self.state.swapped()
    }

    /// `yaw`: where its body faces.
    pub fn act(&mut self, action: EntityAction, rig: &Rig, yaw: f32) {
        // What came before is played first, so that the action starts now.
        self.catch_up(rig, yaw);
        if matches!(action, EntityAction::Attack | EntityAction::Die) {
            self.drawing = 0.0;
        }
        match action {
            EntityAction::Draw => self.drawing = DRAWN,
            EntityAction::Attack | EntityAction::Batter if self.still => {}
            EntityAction::Attack | EntityAction::Batter => self.state.attack(),
            EntityAction::Hurt => {
                if !self.still {
                    self.state.hurt();
                }
                self.flash = FLASH;
            }
            // Seen by their sounds and particles only.
            EntityAction::Eat
            | EntityAction::Love
            | EntityAction::Born
            | EntityAction::Shear
            | EntityAction::Milk
            | EntityAction::Dye
            | EntityAction::Lay
            | EntityAction::Tame
            | EntityAction::Help
            | EntityAction::Taunt
            | EntityAction::Burn
            | EntityAction::Swell
            | EntityAction::Hear
            | EntityAction::Burst
            | EntityAction::Murmur => {}
            EntityAction::Die if self.is_dying() => {}
            EntityAction::Die => {
                self.flash = FLASH;
                self.remaining = Some(f64::from(rig.death_seconds()) + LYING);
            }
        }
    }

    pub fn is_dying(&self) -> bool {
        self.remaining.is_some()
    }

    /// Lying on the ground, or falling there.
    pub fn is_down(&self) -> bool {
        self.is_dying() || self.posing.stance == Stance::Lie
    }

    /// The end of a dead creature was shown.
    pub fn is_gone(&self) -> bool {
        self.remaining.is_some_and(|remaining| remaining <= 0.0)
    }

    /// It was drawn `before`, it is now `after`, `seconds` later.
    pub fn follow(&mut self, before: ModelPose, after: ModelPose, seconds: f64) {
        let (sin, cos) = f64::from(after.yaw).sin_cos();
        let forward = DVec3::new(sin, 0.0, -cos);
        let moved = after.position - before.position;
        self.covered += moved.dot(forward);
        self.climbed += moved.y;
        self.pending += seconds;
        self.flash = (self.flash - seconds).max(0.0);
        self.drawing = (self.drawing - seconds).max(0.0);
        if let Some(gaze) = &mut self.gaze {
            gaze.elapsed += seconds;
        }
        if let Some(remaining) = &mut self.remaining {
            *remaining -= seconds;
        }
    }

    /// Works out the pose again when its turn has come.
    pub fn refresh(&mut self, rig: &Rig, refresh: Refresh, yaw: f32, clock: f64) {
        let slot = if refresh.period > 0.0 {
            (clock / refresh.period + self.phase).floor() as i64
        } else {
            i64::MIN
        };
        let turn = slot == i64::MIN || slot != self.slot;
        if !turn && self.pose.len() == rig.bones.len() {
            return;
        }
        self.slot = slot;
        self.still = refresh.still;
        self.catch_up(rig, yaw);
        self.pose.clear();
        if refresh.still && !self.is_dying() {
            rig.rest_pose(&mut self.pose);
        } else {
            rig.pose(&self.state, refresh.detail, &mut self.pose);
        }
    }

    fn catch_up(&mut self, rig: &Rig, yaw: f32) {
        if self.pending <= 0.0 {
            return;
        }
        let [look_yaw, look_pitch] = self.gaze.map_or([yaw, 0.0], |gaze| gaze.now());
        // Blocks per second of a creature of the usual size.
        let pace = 1.0 / (self.pending * f64::from(self.scale));
        let moving = AnimationInput {
            speed: (self.covered * pace) as f32,
            look_yaw: shortest_turn(yaw, look_yaw),
            look_pitch,
            stance: self.posing.stance,
            rise: (self.climbed * pace) as f32,
            sneaking: self.posing.sneaking,
            working: self.posing.working,
            consuming: self.posing.consuming,
            drawing: self.posing.drawing || self.drawing > 0.0,
            dead: false,
        };
        let input = AnimationInput {
            dead: self.is_dying(),
            // As it is shown, so that it falls from there.
            ..if self.still {
                AnimationInput::default()
            } else {
                moving
            }
        };
        let mut left = self.pending.min(CATCH_UP);
        while left > 0.0 {
            self.state
                .advance(&rig.motion, &input, left.min(STEP) as f32);
            left -= STEP;
        }
        (self.pending, self.covered, self.climbed) = (0.0, 0.0, 0.0);
    }

    #[cfg(test)]
    pub fn gaze(&self) -> Option<[f32; 2]> {
        self.gaze.map(|gaze| gaze.now())
    }

    /// One matrix per bone of its rig, as last refreshed.
    pub fn pose(&self) -> &[Affine3A] {
        &self.pose
    }

    /// How red it is, 0 to 1.
    pub fn flash(&self) -> f32 {
        (self.flash / FLASH) as f32
    }
}
