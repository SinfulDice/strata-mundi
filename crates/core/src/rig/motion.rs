//! An animation tied to the bones of one rig: no name is looked up while playing.

use super::Bone;
use super::def::{AnimationDef, Channel, ClipDef, RigDef, TrackDef, Wave};
use super::state::overlap;
use glam::Vec3;

const MAX_TRACKS: usize = 128;
const MAX_AMOUNT: f32 = 360.0;
const MAX_LENGTH: f32 = 600.0;
/// The body of a creature stays there meanwhile.
const MAX_DEATH: f32 = 5.0;
const SIXTEENTH: f32 = 1.0 / 16.0;

/// The parts of an animation; the index of each in `Motion::clips`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Clip {
    Idle,
    Walk,
    Run,
    Air,
    Swim,
    Climb,
    Rest,
    Lie,
    Ride,
    Sneak,
    Work,
    Consume,
    Draw,
    Attack,
    Hurt,
    Swap,
    Death,
}

pub(super) const CLIPS: usize = 17;
/// Their weights add up to 1, with `DOWN`.
const LASTING: [Clip; 8] = [
    Clip::Idle,
    Clip::Walk,
    Clip::Run,
    Clip::Air,
    Clip::Swim,
    Clip::Climb,
    Clip::Rest,
    Clip::Ride,
];
/// Those of a creature on the ground.
const DOWN: [Clip; 2] = [Clip::Lie, Clip::Death];
/// Added over them.
const LAYERS: [Clip; 4] = [Clip::Sneak, Clip::Work, Clip::Consume, Clip::Draw];
const SHOTS: [Clip; 3] = [Clip::Attack, Clip::Hurt, Clip::Swap];

#[derive(Debug, Clone, Default)]
pub struct Motion {
    pub walk_speed: f32,
    pub run_speed: f32,
    pub blend: f32,
    pub(super) clips: [BoundClip; CLIPS],
    pub(super) looks: Vec<BoundLook>,
}

#[derive(Debug, Clone, Default)]
pub(super) struct BoundClip {
    pub length: f32,
    pub tracks: Vec<BoundTrack>,
}

#[derive(Debug, Clone, Copy)]
pub(super) struct BoundTrack {
    pub bone: usize,
    pub channel: Channel,
    /// Radians or blocks.
    pub center: f32,
    pub amplitude: f32,
    pub frequency: f32,
    pub phase: f32,
    pub wave: Wave,
    pub fine: bool,
}

/// Radians.
#[derive(Debug, Clone, Copy)]
pub(super) struct BoundLook {
    pub bone: usize,
    pub share: f32,
    pub max_pitch: f32,
    pub max_yaw: f32,
}

impl AnimationDef {
    fn clips(&self) -> [(&'static str, &ClipDef); CLIPS] {
        [
            ("idle", &self.idle),
            ("walk", &self.walk),
            ("run", &self.run),
            ("air", &self.air),
            ("swim", self.swim.as_ref().unwrap_or(&self.air)),
            ("climb", self.climb.as_ref().unwrap_or(&self.walk)),
            ("rest", &self.rest),
            ("lie", self.lie.as_ref().unwrap_or(&self.rest)),
            ("ride", self.ride.as_ref().unwrap_or(&self.rest)),
            ("sneak", &self.sneak),
            ("work", &self.work),
            ("consume", &self.consume),
            ("draw", &self.draw),
            ("attack", &self.attack),
            ("hurt", &self.hurt),
            ("swap", &self.swap),
            ("death", &self.death),
        ]
    }

    pub(super) fn validate(&self) -> Result<(), String> {
        let speeds =
            0.01 <= self.walk_speed && self.walk_speed < self.run_speed && self.run_speed <= 100.0;
        if !speeds {
            return Err("speeds: 0.01 ≤ `walk_speed` < `run_speed` ≤ 100".into());
        }
        if !(0.01..=5.0).contains(&self.blend) {
            return Err("`blend` must be between 0.01 and 5 seconds".into());
        }
        for (name, clip) in self.clips() {
            let longest = if name == "death" {
                MAX_DEATH
            } else {
                MAX_LENGTH
            };
            if !(0.01..=longest).contains(&clip.length) {
                return Err(format!(
                    "`{name}`: `length` must be between 0.01 and {longest}"
                ));
            }
            if clip.tracks.len() > MAX_TRACKS {
                return Err(format!("`{name}`: at most {MAX_TRACKS} tracks"));
            }
            if let Some(track) = clip.tracks.iter().find(|track| !track.is_valid()) {
                return Err(format!(
                    "`{name}`: track of `{}`: center and amplitude within ±{MAX_AMOUNT}, \
                     frequency from 0 to 32, phase within ±1",
                    track.role
                ));
            }
        }
        let bad = |value: f32, max: f32| !(0.0..=max).contains(&value);
        let wrong = (self.look.iter()).find(|look| {
            bad(look.share, 1.0) || bad(look.max_pitch, 90.0) || bad(look.max_yaw, 180.0)
        });
        wrong.map_or(Ok(()), |look| {
            let role = &look.role;
            Err(format!(
                "look of `{role}`: share up to 1, max_pitch up to 90, max_yaw up to 180"
            ))
        })
    }

    fn moves(&self, role: &str) -> bool {
        let tracks = self.clips().into_iter().flat_map(|(_, clip)| &clip.tracks);
        tracks.map(|track| &track.role).any(|r| r == role)
            || self.look.iter().any(|look| look.role == role)
    }
}

impl TrackDef {
    fn is_valid(&self) -> bool {
        self.center.abs() <= MAX_AMOUNT
            && self.amplitude.abs() <= MAX_AMOUNT
            && (0.0..=32.0).contains(&self.frequency)
            && self.phase.abs() <= 1.0
    }
}

impl Motion {
    /// An animation may move roles the rig does not have (a cow without a mane), but a
    /// role of the rig nothing moves is a typing mistake, or a pack older than the rig:
    /// what is wrong, for each. That bone stays still.
    pub(super) fn unmoved(animation: &AnimationDef, rig: &RigDef) -> Vec<String> {
        let roles = rig.bones.iter().flat_map(|bone| {
            let still = bone.roles.iter().filter(|role| !animation.moves(role));
            still.map(move |role| (&bone.name, role))
        });
        roles
            .map(|(bone, role)| format!("bone `{bone}`: its animation moves no role `{role}`"))
            .collect()
    }

    pub(super) fn bind(animation: &AnimationDef, rig: &RigDef, bones: &[Bone]) -> Self {
        let players = |role: &str| {
            let bones = bones.iter().enumerate();
            let defs = bones.filter_map(|(index, bone)| {
                Some((index, rig.bones.iter().find(|def| def.name == bone.name)?))
            });
            let role = role.to_owned();
            defs.filter(move |(_, def)| def.roles.contains(&role))
        };
        let clips = animation.clips().map(|(name, clip)| {
            let tracks = clip.tracks.iter().flat_map(|track| {
                players(&track.role).map(move |(bone, def)| {
                    let gain = def.gain * track.channel.unit() * reflect(def.mirror, track.channel);
                    BoundTrack {
                        bone,
                        channel: track.channel,
                        center: track.center * gain,
                        amplitude: track.amplitude * gain,
                        frequency: track.frequency,
                        phase: track.phase + def.phase,
                        wave: track.wave,
                        fine: track.fine,
                    }
                })
            });
            let travelled = matches!(name, "walk" | "run" | "climb");
            BoundClip {
                length: clip.length * if travelled { rig.pace } else { 1.0 },
                tracks: tracks.collect(),
            }
        });
        let looks = animation.look.iter().flat_map(|look| {
            players(&look.role).map(|(bone, _)| BoundLook {
                bone,
                share: look.share,
                max_pitch: look.max_pitch.to_radians(),
                max_yaw: look.max_yaw.to_radians(),
            })
        });
        Self {
            walk_speed: animation.walk_speed * rig.pace,
            run_speed: animation.run_speed * rig.pace,
            blend: animation.blend,
            looks: looks.collect(),
            clips,
        }
    }

    pub(super) fn clip(&self, clip: Clip) -> &BoundClip {
        &self.clips[clip as usize]
    }

    /// How far `bone` can be moved. The weights of the lasting clips add up to 1, so the
    /// farthest of them counts; the layers and the blows come on top.
    pub(super) fn span(&self, bone: usize, down: bool) -> Span {
        let first = self.clip(Clip::Idle).span(bone);
        let more = DOWN.iter().filter(|_| down);
        let mut span = LASTING.iter().chain(more).fold(first, |widest, &clip| {
            let span = self.clip(clip).span(bone);
            Span {
                angle: widest.angle.max(span.angle),
                low: widest.low.min(span.low),
                high: widest.high.max(span.high),
            }
        });
        let layers = LAYERS.map(|clip| (clip, 1.0));
        let shots = SHOTS.map(|clip| (clip, overlap(self.clip(clip).length, self.blend)));
        for (clip, weight) in layers.into_iter().chain(shots) {
            let added = self.clip(clip).span(bone);
            span.angle += added.angle * weight;
            span.low += added.low.min(Vec3::ZERO) * weight;
            span.high += added.high.max(Vec3::ZERO) * weight;
        }
        let looks = self.looks.iter().filter(|look| look.bone == bone);
        span.angle += looks.map(|look| look.max_pitch + look.max_yaw).sum::<f32>();
        span
    }
}

/// Most radians a bone turns by, and its slides in blocks.
#[derive(Debug, Clone, Copy, Default)]
pub(super) struct Span {
    pub angle: f32,
    pub low: Vec3,
    pub high: Vec3,
}

impl BoundClip {
    fn span(&self, bone: usize) -> Span {
        let mut span = Span::default();
        for track in self.tracks.iter().filter(|t| t.bone == bone) {
            let (center, sweep) = (track.center, track.amplitude.abs());
            let axis = match track.channel {
                Channel::X => Vec3::X,
                Channel::Y => Vec3::Y,
                Channel::Z => Vec3::Z,
                Channel::Pitch | Channel::Yaw | Channel::Roll => {
                    span.angle += center.abs() + sweep;
                    continue;
                }
            };
            span.low += axis * (center - sweep);
            span.high += axis * (center + sweep);
        }
        span
    }
}

impl Channel {
    pub(super) fn is_move(self) -> bool {
        matches!(self, Self::X | Self::Y | Self::Z)
    }

    fn unit(self) -> f32 {
        if self.is_move() {
            SIXTEENTH
        } else {
            std::f32::consts::PI / 180.0
        }
    }
}

fn reflect(mirror: bool, channel: Channel) -> f32 {
    match channel {
        Channel::Yaw | Channel::Roll | Channel::X if mirror => -1.0,
        _ => 1.0,
    }
}
