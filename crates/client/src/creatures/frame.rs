//! The creatures of one image as the card wants them. Its memory is kept from one image
//! to the next: nothing is allocated once it has grown.

use bytemuck::{Pod, Zeroable};
use glam::{Affine3A, Vec3};
use std::ops::Range;
use strata_core::content::{RigId, SkinId};
use strata_core::light::{MAX_LIGHT, PackedLight};
use strata_protocol::NetEntity;

/// Matrices sent for one image (0.8 MB): some 1,400 cows. Past it, only the nearest
/// creatures are drawn.
pub const MAX_BONES_DRAWN: usize = 16_384;

/// A bone's matrix without its last row, row by row.
pub type BoneRows = [[f32; 4]; 3];

#[repr(C)]
#[derive(Debug, Clone, Copy, PartialEq, Pod, Zeroable)]
pub struct CreatureInstance {
    /// Its feet, relative to the camera.
    pub position: [f32; 3],
    pub first_bone: u32,
    /// Sine and cosine of its yaw.
    pub facing: [f32; 2],
    /// Sky and block light, 0 to 1.
    pub light: [f32; 2],
    /// Its skin in the atlas: corner and size, 0 to 1.
    pub skin: [f32; 4],
    /// How red a blow left it, 0 to 1.
    pub flash: f32,
}

/// Where something is drawn.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum Layer {
    World,
    /// Before the eyes, over the world: the player's own arms.
    View,
}

/// Creatures of one rig: one draw call.
#[derive(Debug, Clone, PartialEq)]
pub struct Batch {
    pub layer: Layer,
    pub rig: RigId,
    pub instances: Range<u32>,
}

#[derive(Debug, Clone, Copy)]
struct Candidate {
    id: NetEntity,
    distance: f32,
    bones: usize,
}

#[derive(Debug, Default)]
pub struct CreatureFrame {
    /// Places of the skins in the atlas, by `SkinId` (the whole picture by default).
    pub skins: Vec<[f32; 4]>,
    candidates: Vec<Candidate>,
    drawn: Vec<(Layer, RigId, CreatureInstance)>,
    pub bones: Vec<BoneRows>,
    pub instances: Vec<CreatureInstance>,
    pub batches: Vec<Batch>,
}

impl CreatureFrame {
    pub fn clear(&mut self) {
        self.candidates.clear();
        self.drawn.clear();
        self.bones.clear();
        self.instances.clear();
        self.batches.clear();
    }

    /// A creature that may be drawn, `distance` blocks away (`None`: out of view).
    pub(crate) fn consider(&mut self, id: NetEntity, distance: Option<f32>, bones: usize) {
        self.candidates.extend(distance.map(|distance| Candidate {
            id,
            distance,
            bones,
        }));
    }

    /// The nearest first, as many as the card's memory takes.
    pub(crate) fn keep_nearest(&mut self) {
        (self.candidates)
            .sort_unstable_by(|a, b| a.distance.total_cmp(&b.distance).then(a.id.cmp(&b.id)));
        let mut bones = 0;
        let fit = self.candidates.iter().take_while(|candidate| {
            bones += candidate.bones;
            bones <= MAX_BONES_DRAWN
        });
        let count = fit.count();
        self.candidates.truncate(count);
    }

    pub(crate) fn candidate(&self, index: usize) -> Option<(NetEntity, f32)> {
        self.candidates.get(index).map(|c| (c.id, c.distance))
    }

    /// Draws `pose` with a rig and a skin, at a place relative to the camera and a yaw;
    /// refused once the frame is full.
    pub fn add(
        &mut self,
        model: (RigId, SkinId),
        pose: &[Affine3A],
        place: (Vec3, f32),
        light: (PackedLight, f32),
    ) {
        self.add_to(Layer::World, model, pose, place, light);
    }

    /// `add` in either layer; in the view, places are relative to the eyes, -Z ahead.
    pub fn add_to(
        &mut self,
        layer: Layer,
        (rig, skin): (RigId, SkinId),
        pose: &[Affine3A],
        (position, yaw): (Vec3, f32),
        (light, flash): (PackedLight, f32),
    ) {
        if self.bones.len() + pose.len() > MAX_BONES_DRAWN {
            return;
        }
        let max = f32::from(MAX_LIGHT);
        let skin = self.skins.get(usize::from(skin.0)).copied();
        let instance = CreatureInstance {
            position: position.to_array(),
            first_bone: self.bones.len() as u32,
            facing: yaw.sin_cos().into(),
            light: [light.sky(), light.block()].map(|level| f32::from(level) / max),
            skin: skin.unwrap_or([0.0, 0.0, 1.0, 1.0]),
            flash,
        };
        self.drawn.push((layer, rig, instance));
        self.bones.extend(pose.iter().map(rows));
    }

    /// Groups what was added by rig, the first added first (near ones hide the others).
    /// Call it again after adding more.
    pub fn batch(&mut self) {
        self.instances.clear();
        self.batches.clear();
        self.drawn
            .sort_unstable_by_key(|(layer, rig, instance)| (*layer, rig.0, instance.first_bone));
        for (index, (layer, rig, instance)) in (0..).zip(&self.drawn) {
            self.instances.push(*instance);
            match self.batches.last_mut() {
                Some(batch) if (batch.layer, batch.rig) == (*layer, *rig) => {
                    batch.instances.end = index + 1;
                }
                _ => self.batches.push(Batch {
                    layer: *layer,
                    rig: *rig,
                    instances: index..index + 1,
                }),
            }
        }
    }
}

impl CreatureFrame {
    /// Leaves out what is before the eyes.
    pub fn drop_view(&mut self) {
        self.batches.retain(|batch| batch.layer != Layer::View);
    }
}

fn rows(bone: &Affine3A) -> BoneRows {
    let [x, y, z, w] = bone.to_cols_array_2d();
    std::array::from_fn(|row| [x[row], y[row], z[row], w[row]])
}
