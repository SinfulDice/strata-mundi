//! Articulated models (`rigs/<name>.ron`): named bones holding cubes, moved by an
//! animation of the pack (`animations/<name>.ron`). Everything here is pure: a rig and an
//! `AnimationState` give one matrix per bone, the client only draws them.
//!
//! A model faces -Z, its feet at the origin; +X is its right side.

mod build;
mod def;
mod motion;
mod pose;
mod quads;
mod reach;
mod state;

pub(crate) use build::turn_degrees;
pub use def::{AnimationDef, AttachPoint, Channel, ClipDef, LookDef, RigDef, TrackDef, Wave};
pub use motion::Motion;
pub use quads::RigQuad;
pub use reach::Reach;
pub use state::{AnimationInput, AnimationState, Stance};

use crate::content::{Registry, RigId, SkinId};
use crate::pack::{PackError, PackSet, Sourced};
use crate::texture::RgbaImage;
use glam::{Affine3A, Quat, Vec3};
use std::path::Path;

/// Most bones in a rig: one frame's pose fits on the stack.
pub const MAX_BONES: usize = 64;

/// A loaded model, in blocks. Parents always come before their children.
#[derive(Debug, Clone)]
pub struct Rig {
    pub bones: Vec<Bone>,
    pub cubes: Vec<Cube>,
    pub skin: SkinId,
    /// How it moves, already tied to its bones.
    pub motion: Motion,
    texture_size: (u32, u32),
    attachments: Vec<Attachment>,
    /// Alive, then dying (it falls over): see `reach`.
    reach: [Reach; 2],
}

#[derive(Debug, Clone, PartialEq)]
pub struct Bone {
    pub name: String,
    pub parent: Option<usize>,
    /// Where it turns, in the model at rest.
    pub pivot: Vec3,
    /// Its turn at rest.
    pub rest: Quat,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Cube {
    pub bone: usize,
    pub min: Vec3,
    pub max: Vec3,
    /// Added on every side without touching the texture.
    pub inflate: f32,
    /// Pixels: corner of the unfolded cube, and its size.
    pub uv: (u32, u32),
    pub size: (u32, u32, u32),
    pub mirror: bool,
}

/// Where something is held, worn or strapped.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Attachment {
    pub point: AttachPoint,
    pub bone: usize,
    /// From the attachment's space to the model at rest.
    pub local: Affine3A,
}

impl Rig {
    /// What holds the model whatever it plays, for culling; larger once `dying`.
    pub fn reach(&self, dying: bool) -> Reach {
        self.reach[usize::from(dying)]
    }

    /// How long it takes to fall over.
    pub fn death_seconds(&self) -> f32 {
        self.motion.clip(motion::Clip::Death).length
    }

    fn measure(&mut self) {
        self.reach = [false, true].map(|dying| reach::reach(self, dying));
    }

    /// Pixels of the skin as the model was drawn for.
    pub fn texture_size(&self) -> (u32, u32) {
        self.texture_size
    }

    pub fn bone(&self, name: &str) -> Option<usize> {
        self.bones.iter().position(|bone| bone.name == name)
    }

    pub fn attachment(&self, point: AttachPoint) -> Option<&Attachment> {
        self.attachments.iter().find(|a| a.point == point)
    }
}

/// `skins` are only looked up. A rig that cannot be built is reported and left out; one
/// without its skin or animation is kept, magenta or still.
pub(crate) fn load_rigs(
    packs: &PackSet,
    skins: &Registry<SkinId, RgbaImage>,
    errors: &mut Vec<PackError>,
) -> Registry<RigId, Rig> {
    let mut animations = packs.layered::<AnimationDef>("animations", errors);
    animations.retain(|_, Sourced { value, source }| {
        let checked = value.validate();
        report(checked, source, errors).is_some()
    });
    let mut rigs = Registry::default();
    for (id, Sourced { value, source }) in packs.layered::<RigDef>("rigs", errors) {
        let Some(mut rig) = report(build::build(&value), &source, errors) else {
            continue;
        };
        let skin = find_skin(&value, skins);
        rig.skin = report(skin, &source, errors).unwrap_or(SkinId::MISSING);
        let motion = match animations.get(&value.animation) {
            Some(animation) => Motion::bind(&animation.value, &value, &rig.bones),
            None => Err(format!("unknown animation `{}`", value.animation)),
        };
        if let Some(motion) = report(motion, &source, errors) {
            rig.motion = motion;
        }
        rig.measure();
        if rigs.insert(id, rig).is_none() {
            errors.push(PackError::invalid(&source, "too many rigs"));
        }
    }
    rigs
}

fn report<T>(result: Result<T, String>, source: &Path, errors: &mut Vec<PackError>) -> Option<T> {
    result
        .map_err(|message| errors.push(PackError::invalid(source, message)))
        .ok()
}

/// A skin may be drawn finer than its rig says, by a whole factor.
fn find_skin(def: &RigDef, skins: &Registry<SkinId, RgbaImage>) -> Result<SkinId, String> {
    let known = skins
        .key(&def.skin)
        .and_then(|id| Some((id, skins.get(id)?)));
    let (id, image) = known.ok_or_else(|| format!("unknown skin `{}`", def.skin))?;
    let (width, height) = def.texture_size;
    let factor = image.width() / width.max(1);
    if id != SkinId::MISSING
        && (factor == 0 || (width * factor, height * factor) != (image.width(), image.height()))
    {
        return Err(format!(
            "skin `{}` is {}×{} px, the rig expects {width}×{height} or a multiple",
            def.skin,
            image.width(),
            image.height()
        ));
    }
    Ok(id)
}

#[cfg(test)]
#[path = "tests.rs"]
mod tests;
