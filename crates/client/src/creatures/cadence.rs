//! How often the pose of a creature is worked out again, by its distance.

use serde::{Deserialize, Serialize};

/// Graphics option: how smoothly creatures move their limbs. They glide at every image
/// whatever it says.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum AnimationQuality {
    /// Creatures keep still limbs, but still fall when they die.
    Off,
    Reduced,
    #[default]
    Full,
}

/// How to work out a pose.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Refresh {
    /// Seconds between two poses, 0 for every image.
    pub period: f64,
    /// See `Rig::pose`.
    pub detail: f32,
    pub still: bool,
}

/// Up to a distance in blocks, poses per second (infinite: every image).
type Steps = [(f32, f64); 4];
const FULL: Steps = [
    (16.0, f64::INFINITY),
    (32.0, 30.0),
    (64.0, 15.0),
    (f32::INFINITY, 8.0),
];
const REDUCED: Steps = [
    (6.0, f64::INFINITY),
    (16.0, 15.0),
    (32.0, 10.0),
    (f32::INFINITY, 5.0),
];

impl AnimationQuality {
    pub const ALL: [AnimationQuality; 3] = [Self::Off, Self::Reduced, Self::Full];

    pub const fn id(self) -> &'static str {
        match self {
            Self::Off => "off",
            Self::Reduced => "reduced",
            Self::Full => "full",
        }
    }

    /// For a creature that looks as large as one of its usual size `distance` blocks away.
    pub fn refresh(self, distance: f32) -> Refresh {
        let (steps, detailed, plain) = match self {
            Self::Full => (&FULL, 24.0, 48.0),
            Self::Reduced | Self::Off => (&REDUCED, 8.0, 20.0),
        };
        let step = steps.iter().find(|(end, _)| distance < *end);
        let rate = step.map_or(steps[3].1, |(_, rate)| *rate);
        Refresh {
            period: 1.0 / rate,
            detail: 1.0 - ((distance - detailed) / (plain - detailed)).clamp(0.0, 1.0),
            still: self == Self::Off,
        }
    }
}
