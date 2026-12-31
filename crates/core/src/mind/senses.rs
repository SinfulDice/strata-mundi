//! What a creature may see and hear, whatever the blocks between: `perception.ron` for the
//! rules of all, `senses` for a species.

use crate::light::MAX_LIGHT;
use glam::DVec3;
use serde::Deserialize;

/// Whatever the light and the cone, one knows who touches it, in blocks.
const TOUCH: f64 = 1.0;

#[derive(Debug, Clone, Copy, PartialEq, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct Senses {
    /// How far it sees, in blocks.
    pub sight: f64,
    /// Width of what it sees, in degrees.
    pub cone: f64,
    /// Share of its sight left in full darkness.
    pub dark: f64,
    /// Multiplies how far noises are heard; 0: deaf.
    pub hearing: f64,
    /// Seconds before it forgets who it no longer sees nor hears.
    pub memory: f32,
}

impl Default for Senses {
    fn default() -> Self {
        Self {
            sight: 16.0,
            cone: 140.0,
            dark: 0.5,
            hearing: 1.0,
            memory: 6.0,
        }
    }
}

impl Senses {
    /// With this share of its sight and hearing.
    pub fn dulled(self, share: Option<f64>) -> Self {
        let share = share.unwrap_or(1.0);
        Self {
            sight: self.sight * share,
            hearing: self.hearing * share,
            ..self
        }
    }

    pub(super) fn mistake(&self) -> Option<&'static str> {
        let right = (0.0..=64.0).contains(&self.sight)
            && (1.0..=360.0).contains(&self.cone)
            && (0.0..=1.0).contains(&self.dark)
            && (0.0..=8.0).contains(&self.hearing)
            && (0.0..=600.0).contains(&self.memory);
        (!right).then_some(
            "senses: sight from 0 to 64 blocks, cone from 1 to 360 degrees, dark from 0 to 1, \
             hearing from 0 to 8, memory from 0 to 600 seconds",
        )
    }
}

/// What makes a noise.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Noise {
    Step,
    Run,
    Crouch,
    Land,
    Break,
    Place,
    Door,
    Blow,
    /// A thing thrown, or an arrow, landing.
    Clatter,
}

/// How far each noise is heard, in blocks.
#[derive(Debug, Clone, Copy, PartialEq, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct Loudness {
    pub step: f64,
    pub run: f64,
    pub crouch: f64,
    pub land: f64,
    pub break_block: f64,
    pub place_block: f64,
    pub door: f64,
    pub blow: f64,
    pub clatter: f64,
}

impl Default for Loudness {
    fn default() -> Self {
        Self {
            step: 7.0,
            run: 14.0,
            crouch: 1.5,
            land: 10.0,
            break_block: 16.0,
            place_block: 10.0,
            door: 12.0,
            blow: 14.0,
            clatter: 12.0,
        }
    }
}

/// `perception.ron`: the same for every creature.
#[derive(Debug, Clone, Copy, PartialEq, Deserialize)]
#[serde(rename = "Perception", default, deny_unknown_fields)]
pub struct Perception {
    /// Share of the distance from which someone crouching is seen.
    pub crouched: f64,
    /// Light from which someone is seen as by day, 1 to 15.
    pub lit: f64,
    pub loudness: Loudness,
}

impl Default for Perception {
    fn default() -> Self {
        Self {
            crouched: 0.6,
            lit: 9.0,
            loudness: Loudness::default(),
        }
    }
}

impl Perception {
    pub(super) fn is_right(&self) -> bool {
        let Loudness {
            step,
            run,
            crouch,
            land,
            break_block,
            place_block,
            door,
            blow,
            clatter,
        } = self.loudness;
        (0.0..=1.0).contains(&self.crouched)
            && (1.0..=f64::from(MAX_LIGHT)).contains(&self.lit)
            && [
                step,
                run,
                crouch,
                land,
                break_block,
                place_block,
                door,
                blow,
                clatter,
            ]
            .iter()
            .all(|radius| (0.0..=64.0).contains(radius))
    }

    pub fn loudness(&self, noise: Noise) -> f64 {
        let loudness = &self.loudness;
        match noise {
            Noise::Step => loudness.step,
            Noise::Run => loudness.run,
            Noise::Crouch => loudness.crouch,
            Noise::Land => loudness.land,
            Noise::Break => loudness.break_block,
            Noise::Place => loudness.place_block,
            Noise::Door => loudness.door,
            Noise::Blow => loudness.blow,
            Noise::Clatter => loudness.clatter,
        }
    }

    /// How far someone is seen from, `light` (0 to 15) being on them.
    pub fn sight(&self, senses: &Senses, light: f64, crouched: bool) -> f64 {
        let lit = (light / self.lit).clamp(0.0, 1.0);
        let posture = if crouched { self.crouched } else { 1.0 };
        senses.sight * (senses.dark + (1.0 - senses.dark) * lit) * posture
    }
}

/// Whether what is at `offset` from the eyes is within a cone of `width` degrees around
/// where they look: its yaw and pitch, in radians.
pub fn in_cone(offset: DVec3, [yaw, pitch]: [f32; 2], width: f64) -> bool {
    let ((sin, cos), (up, flat)) = (f64::from(yaw).sin_cos(), f64::from(pitch).sin_cos());
    let ahead = DVec3::new(sin * flat, up, -cos * flat);
    let distance = offset.length();
    distance <= TOUCH || offset.dot(ahead) >= distance * (width.to_radians() / 2.0).cos()
}

/// The yaw and pitch that look along `offset`.
pub fn look_angles(offset: DVec3) -> [f32; 2] {
    let flat = offset.x.hypot(offset.z);
    let yaw = offset.x.atan2(-offset.z);
    [yaw as f32, offset.y.atan2(flat) as f32]
}
