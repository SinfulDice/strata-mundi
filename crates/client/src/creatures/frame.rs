//! The creatures of one image as the card wants them. Its memory is kept from one image
//! to the next: nothing is allocated once it has grown.

use super::outfit::Garment;
use bytemuck::{Pod, Zeroable};
use glam::{Affine3A, Vec3};
use std::ops::Range;
use strata_core::content::{RigId, SkinId};
use strata_core::light::{MAX_LIGHT, PackedLight};
use strata_core::rig::MAX_BONES;
use strata_protocol::NetEntity;

/// Matrices sent for one image (0.8 MB): some 1,400 cows. Past it, only the nearest
/// creatures are drawn.
pub const MAX_BONES_DRAWN: usize = 16_384;

/// Models sent for one image: each creature, and each thing it wears.
pub const MAX_MODELS_DRAWN: usize = 4_096;
/// Room left by the creatures for what is added after them: the player, body or arms.
const RESERVED: Cost = Cost {
    bones: 2 * MAX_BONES,
    models: 64,
};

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
    /// Its size over that of its model.
    pub scale: f32,
    /// Multiplies its colours, linear.
    pub tint: [f32; 3],
}

/// One creature to draw.
#[derive(Debug, Clone, Copy)]
pub struct Drawn<'a> {
    pub rig: RigId,
    pub skin: SkinId,
    /// Rigs worn over `rig` (`Rig::over`), drawn with the same matrices.
    pub over: &'a [Garment],
    /// One matrix per bone of `rig`.
    pub pose: &'a [Affine3A],
    /// Relative to the camera; in the view, to the eyes, -Z ahead.
    pub position: Vec3,
    pub yaw: f32,
    pub scale: f32,
    pub light: PackedLight,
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
    cost: Cost,
}

/// What a creature takes of the card's memory, worn things included.
#[derive(Debug, Clone, Copy, Default)]
pub(crate) struct Cost {
    pub bones: usize,
    pub models: usize,
}

impl Cost {
    fn plus(self, other: Self) -> Self {
        Self {
            bones: self.bones + other.bones,
            models: self.models + other.models,
        }
    }

    fn fits(self) -> bool {
        self.bones <= MAX_BONES_DRAWN && self.models <= MAX_MODELS_DRAWN
    }
}

/// What `CreatureFrame::batch` sorts.
#[derive(Debug, Clone, Copy)]
struct Entry {
    layer: Layer,
    rig: RigId,
    instance: CreatureInstance,
}

#[derive(Debug, Default)]
pub struct CreatureFrame {
    /// Places of the skins in the atlas, by `SkinId` (the whole picture by default).
    pub skins: Vec<[f32; 4]>,
    /// The place among `skins` of the picture the player chose, once it is loaded.
    pub custom_skin: Option<SkinId>,
    candidates: Vec<Candidate>,
    drawn: Vec<(u32, Entry)>,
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
    pub(crate) fn consider(&mut self, id: NetEntity, distance: Option<f32>, cost: Cost) {
        (self.candidates).extend(distance.map(|distance| Candidate { id, distance, cost }));
    }

    /// The nearest first, as many as the card's memory takes.
    pub(crate) fn keep_nearest(&mut self) {
        (self.candidates)
            .sort_unstable_by(|a, b| a.distance.total_cmp(&b.distance).then(a.id.cmp(&b.id)));
        let mut taken = RESERVED;
        let fit = self.candidates.iter().take_while(|candidate| {
            taken = taken.plus(candidate.cost);
            taken.fits()
        });
        let count = fit.count();
        self.candidates.truncate(count);
    }

    pub(crate) fn candidate(&self, index: usize) -> Option<(NetEntity, f32)> {
        self.candidates.get(index).map(|c| (c.id, c.distance))
    }

    /// `add` for what comes after the creatures, which leaves the player their room.
    pub fn add_if_room(&mut self, layer: Layer, thing: &Drawn<'_>) -> bool {
        let taken = Cost {
            bones: self.bones.len() + thing.pose.len(),
            models: self.drawn.len() + 1,
        };
        taken.plus(RESERVED).fits() && self.add(layer, thing)
    }

    /// Draws a creature with all it wears, or nothing once the frame is full: returns
    /// whether it was drawn.
    pub fn add(&mut self, layer: Layer, creature: &Drawn<'_>) -> bool {
        let taken = Cost {
            bones: self.bones.len(),
            models: self.drawn.len(),
        };
        let cost = Cost {
            bones: creature.pose.len(),
            models: 1 + creature.over.len(),
        };
        if !taken.plus(cost).fits() {
            return false;
        }
        let light = [creature.light.sky(), creature.light.block()];
        let bare = CreatureInstance {
            position: creature.position.to_array(),
            first_bone: self.bones.len() as u32,
            facing: creature.yaw.sin_cos().into(),
            light: light.map(|level| f32::from(level) / f32::from(MAX_LIGHT)),
            skin: self.place_of(creature.skin),
            flash: creature.flash,
            scale: creature.scale,
            tint: [1.0; 3],
        };
        self.push(layer, creature.rig, bare);
        for worn in creature.over {
            let instance = CreatureInstance {
                skin: self.place_of(worn.skin),
                tint: worn.tint,
                ..bare
            };
            self.push(layer, worn.rig, instance);
        }
        self.bones.extend(creature.pose.iter().map(rows));
        true
    }

    fn place_of(&self, skin: SkinId) -> [f32; 4] {
        let place = self.skins.get(usize::from(skin.0));
        place.copied().unwrap_or([0.0, 0.0, 1.0, 1.0])
    }

    fn push(&mut self, layer: Layer, rig: RigId, instance: CreatureInstance) {
        let entry = Entry {
            layer,
            rig,
            instance,
        };
        self.drawn.push((self.drawn.len() as u32, entry));
    }

    /// Groups what was added by rig, the first added first (near ones hide the others).
    /// Call it again after adding more.
    pub fn batch(&mut self) {
        self.instances.clear();
        self.batches.clear();
        self.drawn
            .sort_unstable_by_key(|(order, entry)| (entry.layer, entry.rig, *order));
        for (index, (_, entry)) in (0..).zip(&self.drawn) {
            self.instances.push(entry.instance);
            match self.batches.last_mut() {
                Some(batch) if (batch.layer, batch.rig) == (entry.layer, entry.rig) => {
                    batch.instances.end = index + 1;
                }
                _ => self.batches.push(Batch {
                    layer: entry.layer,
                    rig: entry.rig,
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
