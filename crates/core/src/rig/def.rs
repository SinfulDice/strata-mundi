//! Rigs and animations as packs write them. Angles are degrees `(pitch, yaw, roll)`:
//! positive pitch looks up or swings a leg forward, positive yaw turns right, positive
//! roll leans right.

use crate::id::Identifier;
use serde::Deserialize;

type Triple = (f32, f32, f32);

/// `rigs/<name>.ron`. Lengths are pixels, `density` of them per block, from the feet.
#[derive(Debug, Clone, Deserialize)]
#[serde(rename = "Rig", deny_unknown_fields)]
pub struct RigDef {
    pub skin: Identifier,
    /// Size of the skin the `uv` are written for.
    pub texture_size: (u32, u32),
    /// Another rig this one is worn over (armour, wool, saddle): it is drawn with the pose
    /// of that one. Its bones only need a name and cubes, and it has no `animation`.
    #[serde(default)]
    pub over: Option<Identifier>,
    #[serde(default)]
    pub animation: Option<Identifier>,
    #[serde(default = "sixteen")]
    pub density: f32,
    /// Multiplies the strides and speeds of the animation: above 1 for longer legs.
    #[serde(default = "one")]
    pub pace: f32,
    pub bones: Vec<BoneDef>,
    #[serde(default)]
    pub attachments: Vec<AttachmentDef>,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename = "Bone", deny_unknown_fields)]
pub struct BoneDef {
    pub name: String,
    #[serde(default)]
    pub parent: Option<String>,
    /// In the model at rest, like the cubes, before any rotation.
    #[serde(default)]
    pub pivot: Option<Triple>,
    #[serde(default)]
    pub rotation: Triple,
    /// What animations move it by.
    #[serde(default)]
    pub roles: Vec<String>,
    /// Part of a wave (0 to 1) it is ahead of the other bones of its roles, whatever the
    /// `frequency`: at 0.5, two legs are always opposed.
    #[serde(default)]
    pub phase: f32,
    /// Multiplies its movements.
    #[serde(default = "one")]
    pub gain: f32,
    /// Moves like the reflection of the other side: yaw, roll and x are reversed.
    #[serde(default)]
    pub mirror: bool,
    #[serde(default)]
    pub cubes: Vec<CubeDef>,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename = "Cube", deny_unknown_fields)]
pub struct CubeDef {
    /// Lowest corner.
    pub from: Triple,
    /// A size of 0 makes a flat picture (ears, fins).
    pub size: (u32, u32, u32),
    /// Top left corner of the unfolded cube on the skin.
    pub uv: (u32, u32),
    /// Pixels added on every side, without changing the texture.
    #[serde(default)]
    pub inflate: f32,
    /// Flips the texture left to right.
    #[serde(default)]
    pub mirror: bool,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename = "Attachment", deny_unknown_fields)]
pub struct AttachmentDef {
    pub point: AttachPoint,
    pub bone: String,
    pub at: Triple,
    #[serde(default)]
    pub rotation: Triple,
}

/// Places the game hangs things on.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Deserialize)]
pub enum AttachPoint {
    MainHand,
    OffHand,
    /// Top of the neck: helmets, hats, mob heads.
    Head,
    /// Collars and leads.
    Neck,
    Chest,
    /// Backpacks, capes, saddles, saddlebags.
    Back,
    /// Something long slung across the back: a staff, a bow.
    Slung,
    /// What an animal carries.
    Mouth,
    /// Where a rider sits; on a rider, what rests on the seat.
    Seat,
}

/// `animations/<name>.ron`: how the bones of each role move. Clips blend into each other.
#[derive(Debug, Clone, Deserialize)]
#[serde(rename = "Animation", deny_unknown_fields)]
pub struct AnimationDef {
    /// Blocks per second at which `walk` and `run` play in full.
    pub walk_speed: f32,
    pub run_speed: f32,
    /// Seconds to pass from one clip to another.
    #[serde(default = "blend")]
    pub blend: f32,
    #[serde(default)]
    pub look: Vec<LookDef>,
    /// `length`: seconds per cycle.
    #[serde(default)]
    pub idle: ClipDef,
    /// `length`: blocks travelled per cycle, so that feet do not slide.
    #[serde(default)]
    pub walk: ClipDef,
    #[serde(default)]
    pub run: ClipDef,
    /// Flying or falling; `length`: seconds per cycle.
    #[serde(default)]
    pub air: ClipDef,
    /// `length`: seconds per cycle; plays `air` if left out.
    #[serde(default)]
    pub swim: Option<ClipDef>,
    /// On a ladder or a rope; `length`: blocks climbed per cycle; plays `walk` if left out.
    #[serde(default)]
    pub climb: Option<ClipDef>,
    /// Sitting; `length`: seconds per cycle.
    #[serde(default)]
    pub rest: ClipDef,
    /// Asleep; `length`: seconds per cycle; plays `rest` if left out.
    #[serde(default)]
    pub lie: Option<ClipDef>,
    /// Astride a mount; `length`: seconds per cycle; plays `rest` if left out.
    #[serde(default)]
    pub ride: Option<ClipDef>,
    /// These four play over the others for as long as they last (`length`: seconds per
    /// cycle): crouching, hitting the same thing again and again, eating or drinking,
    /// drawing a bow.
    #[serde(default)]
    pub sneak: ClipDef,
    #[serde(default)]
    pub work: ClipDef,
    #[serde(default)]
    pub consume: ClipDef,
    #[serde(default)]
    pub draw: ClipDef,
    /// Played once in `length` seconds, over the others; eased in and out.
    #[serde(default)]
    pub attack: ClipDef,
    #[serde(default)]
    pub hurt: ClipDef,
    /// Another thing in hand; the held item changes halfway.
    #[serde(default)]
    pub swap: ClipDef,
    /// Reached in `length` seconds, then held.
    #[serde(default)]
    pub death: ClipDef,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename = "Clip", deny_unknown_fields)]
pub struct ClipDef {
    #[serde(default = "one")]
    pub length: f32,
    pub tracks: Vec<TrackDef>,
}

/// One movement of the bones of a role: `center + amplitude × wave`.
#[derive(Debug, Clone, Deserialize)]
#[serde(rename = "Track", deny_unknown_fields)]
pub struct TrackDef {
    pub role: String,
    pub channel: Channel,
    #[serde(default)]
    pub center: f32,
    #[serde(default)]
    pub amplitude: f32,
    /// Waves per cycle of the clip.
    #[serde(default = "one")]
    pub frequency: f32,
    /// Part of a wave (0 to 1) it starts at.
    #[serde(default)]
    pub phase: f32,
    #[serde(default)]
    pub wave: Wave,
    /// Left out on distant creatures.
    #[serde(default)]
    pub fine: bool,
}

/// Turns are in degrees, moves in sixteenths of a block whatever the density.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
pub enum Channel {
    Pitch,
    Yaw,
    Roll,
    X,
    Y,
    Z,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Deserialize)]
pub enum Wave {
    /// -1 to 1.
    #[default]
    Sine,
    /// 0 to 1, twice per wave: a body bobbing at each step.
    Bounce,
}

/// Bones that turn towards what the creature looks at.
#[derive(Debug, Clone, Deserialize)]
#[serde(rename = "Look", deny_unknown_fields)]
pub struct LookDef {
    pub role: String,
    /// Part of the look it takes (a neck and a head share it).
    #[serde(default = "one")]
    pub share: f32,
    /// Farthest it turns, in degrees.
    pub max_pitch: f32,
    pub max_yaw: f32,
}

impl Default for ClipDef {
    fn default() -> Self {
        Self {
            length: 1.0,
            tracks: Vec::new(),
        }
    }
}

fn one() -> f32 {
    1.0
}

fn sixteen() -> f32 {
    16.0
}

fn blend() -> f32 {
    0.15
}
