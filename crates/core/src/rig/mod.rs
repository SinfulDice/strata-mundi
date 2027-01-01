//! Articulated models (`rigs/<name>.ron`): named bones holding cubes, moved by an
//! animation of the pack (`animations/<name>.ron`). Everything here is pure: a rig and an
//! `AnimationState` give one matrix per bone, the client only draws them.
//!
//! A model faces -Z, its feet at the origin; +X is its right side.

mod build;
mod def;
mod draw;
mod motion;
mod part;
mod pose;
mod quads;
mod reach;
mod sheet;
mod state;

pub(crate) use build::turn_degrees;
pub use def::{AnimationDef, AttachPoint, Channel, ClipDef, LookDef, RigDef, TrackDef, Wave};
pub use draw::{Dressed, draw};
pub use motion::Motion;
pub use quads::RigQuad;
pub use reach::Reach;
pub use sheet::{FACE_KEYS, LAYER_KEYS};
pub use state::{AnimationInput, AnimationState, Stance};

use crate::content::{Registry, RigId, SkinId};
use crate::id::Identifier;
use crate::pack::{PackError, PackSet, Sourced};
use crate::texture::RgbaImage;
use glam::{Affine3A, Quat, Vec3};
use std::collections::BTreeMap;
use std::path::Path;

/// Most bones in a rig: one frame's pose fits on the stack.
pub const MAX_BONES: usize = 64;

/// A loaded model, in blocks. Parents always come before their children.
#[derive(Debug, Clone)]
pub struct Rig {
    pub bones: Vec<Bone>,
    pub cubes: Vec<Cube>,
    pub skin: SkinId,
    /// The rig it is worn over, whose bones and pose it shares.
    pub over: Option<RigId>,
    /// How it moves, already tied to its bones.
    pub motion: Motion,
    texture_size: (u32, u32),
    density: f32,
    attachments: Vec<Attachment>,
    /// Up, then down (dying or asleep): see `reach`.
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
    /// What holds the model whatever it plays, for culling; larger once `down`: dying or
    /// asleep.
    pub fn reach(&self, down: bool) -> Reach {
        self.reach[usize::from(down)]
    }

    /// How long it takes to fall over.
    pub fn death_seconds(&self) -> f32 {
        self.motion.clip(motion::Clip::Death).length
    }

    fn measure(&mut self) {
        self.reach = [false, true].map(|down| reach::reach(self, down));
    }

    /// Pixels of the skin as the model was drawn for.
    pub fn texture_size(&self) -> (u32, u32) {
        self.texture_size
    }

    /// Pixels per block it was drawn for.
    pub fn density(&self) -> f32 {
        self.density
    }

    /// How many times finer than the model `skin` is, `None` if it does not fit: it may be
    /// larger by a whole factor.
    pub fn skin_factor(&self, skin: &RgbaImage) -> Option<u32> {
        let (width, height) = self.texture_size;
        let factor = skin.width() / width.max(1);
        let fits = (width * factor, height * factor) == (skin.width(), skin.height());
        (factor > 0 && fits).then_some(factor)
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
    let defs = packs.layered::<RigDef>("rigs", errors);
    // A rig is loaded before those worn over it.
    let (worn, plain): (Vec<_>, Vec<_>) =
        (defs.into_iter()).partition(|(_, def)| def.value.over.is_some());
    let mut rigs = Registry::default();
    for (id, Sourced { value, source }) in plain.into_iter().chain(worn) {
        let built = match &value.over {
            None => build::build(&value),
            Some(base) => build_over(&value, base, &rigs),
        };
        let Some(mut rig) = report(built, &source, errors) else {
            continue;
        };
        let skin = find_skin(&value, &rig, skins);
        rig.skin = report(skin, &source, errors).unwrap_or(SkinId::MISSING);
        if rig.over.is_none() {
            let animation = find_animation(&value, &animations);
            if let Some(animation) = report(animation, &source, errors) {
                let unmoved = Motion::unmoved(animation, &value).into_iter();
                errors.extend(unmoved.map(|message| PackError::invalid(&source, message)));
                rig.motion = Motion::bind(animation, &value, &rig.bones);
            }
        }
        rig.measure();
        if rigs.insert(id, rig).is_none() {
            errors.push(PackError::invalid(&source, "too many rigs"));
        }
    }
    rigs
}

fn build_over(def: &RigDef, base: &Identifier, rigs: &Registry<RigId, Rig>) -> Result<Rig, String> {
    let known = rigs.key(base).and_then(|id| Some((id, rigs.get(id)?)));
    let (id, under) = known.ok_or_else(|| format!("over an unknown rig `{base}`"))?;
    if under.over.is_some() {
        return Err(format!("over `{base}`, which is itself over another rig"));
    }
    if def.animation.is_some() {
        return Err("no `animation`, it moves like the rig it is over".into());
    }
    let mut rig = build::build_over(def, under)?;
    rig.over = Some(id);
    Ok(rig)
}

fn find_animation<'a>(
    def: &RigDef,
    animations: &'a BTreeMap<Identifier, Sourced<AnimationDef>>,
) -> Result<&'a AnimationDef, String> {
    let name = def.animation.as_ref().ok_or("no `animation`")?;
    let animation = animations.get(name);
    let animation = animation.ok_or_else(|| format!("unknown animation `{name}`"))?;
    Ok(&animation.value)
}

fn report<T>(result: Result<T, String>, source: &Path, errors: &mut Vec<PackError>) -> Option<T> {
    result
        .map_err(|message| errors.push(PackError::invalid(source, message)))
        .ok()
}

fn find_skin(
    def: &RigDef,
    rig: &Rig,
    skins: &Registry<SkinId, RgbaImage>,
) -> Result<SkinId, String> {
    let known = skins
        .key(&def.skin)
        .and_then(|id| Some((id, skins.get(id)?)));
    let (id, image) = known.ok_or_else(|| format!("unknown skin `{}`", def.skin))?;
    if id != SkinId::MISSING && rig.skin_factor(image).is_none() {
        let (width, height) = def.texture_size;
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
mod tests;
