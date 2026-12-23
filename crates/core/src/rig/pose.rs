//! From a rig and an animation state to one matrix per bone, without allocating once the
//! output has grown.

use super::build::turn;
use super::def::{AttachPoint, Channel, Wave};
use super::motion::BoundTrack;
use super::{AnimationState, MAX_BONES, Rig};
use glam::{Affine3A, Vec3};
use std::f32::consts::TAU;

#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub(super) struct BoneMove {
    /// Radians: pitch, yaw, roll.
    pub angles: Vec3,
    pub slide: Vec3,
}

pub(super) type Moves = [BoneMove; MAX_BONES];

impl Rig {
    /// Appends `bones.len()` matrices, in the order of `bones`: each takes the cubes of its
    /// bone from the model at rest to their place around the creature's feet.
    ///
    /// `detail` goes from 1 (everything) to 0 (a distant creature: neither look nor `fine`
    /// tracks); lower it little by little to hide the change.
    pub fn pose(&self, state: &AnimationState, detail: f32, out: &mut Vec<Affine3A>) {
        self.place_bones(&self.moves(state, detail), out);
    }

    /// `pose` without any animation.
    pub fn rest_pose(&self, out: &mut Vec<Affine3A>) {
        self.place_bones(&[BoneMove::default(); MAX_BONES], out);
    }

    /// Where `point` is in `pose` (this rig's matrices), around the creature's feet.
    pub fn attached(&self, point: AttachPoint, pose: &[Affine3A]) -> Option<Affine3A> {
        let attachment = self.attachment(point)?;
        Some(*pose.get(attachment.bone)? * attachment.local)
    }

    pub(super) fn moves(&self, state: &AnimationState, detail: f32) -> Moves {
        let detail = detail.clamp(0.0, 1.0);
        let mut moves = [BoneMove::default(); MAX_BONES];
        for playing in state.playing(&self.motion) {
            if playing.weight <= 0.0 {
                continue;
            }
            for track in &self.motion.clip(playing.clip).tracks {
                let weight = playing.weight * if track.fine { detail } else { 1.0 };
                if weight > 0.0 {
                    moves[track.bone].add(track.channel, track.at(playing.cycles) * weight);
                }
            }
        }
        if detail > 0.0 {
            let (yaw, pitch) = state.look();
            for look in &self.motion.looks {
                let part = |angle: f32, max: f32| (angle * look.share).clamp(-max, max) * detail;
                let angles = &mut moves[look.bone].angles;
                angles.x += part(pitch, look.max_pitch);
                angles.y += part(yaw, look.max_yaw);
            }
        }
        moves
    }

    fn place_bones(&self, moves: &Moves, out: &mut Vec<Affine3A>) {
        let start = out.len();
        for (bone, moved) in self.bones.iter().zip(moves) {
            let rotation = if moved.angles == Vec3::ZERO {
                bone.rest
            } else {
                turn(moved.angles) * bone.rest
            };
            let pivot = bone.pivot;
            let origin = pivot + moved.slide - rotation * pivot;
            let local = Affine3A::from_rotation_translation(rotation, origin);
            let placed = match bone.parent {
                Some(parent) => out[start + parent] * local,
                None => local,
            };
            out.push(placed);
        }
    }
}

impl BoneMove {
    fn add(&mut self, channel: Channel, amount: f32) {
        match channel {
            Channel::Pitch => self.angles.x += amount,
            Channel::Yaw => self.angles.y += amount,
            Channel::Roll => self.angles.z += amount,
            Channel::X => self.slide.x += amount,
            Channel::Y => self.slide.y += amount,
            Channel::Z => self.slide.z += amount,
        }
    }
}

impl BoundTrack {
    fn at(&self, cycles: f64) -> f32 {
        // In f64, then cut to one cycle: a clock that ran for days stays smooth.
        let turns = cycles * f64::from(self.frequency) + f64::from(self.phase);
        let wave = (turns.rem_euclid(1.0) as f32 * TAU).sin();
        self.center
            + self.amplitude
                * match self.wave {
                    Wave::Sine => wave,
                    Wave::Bounce => wave.abs(),
                }
    }
}
