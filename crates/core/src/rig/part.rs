//! One bone of a rig and all it carries, taken apart as a model of its own (a head).

use super::{AttachPoint, Cube, Motion, Rig};
use glam::{Affine3A, Quat, Vec3};

impl Rig {
    /// Bone `root` with what hangs from it, turned as at rest, `scale` times as large, the
    /// middle of its base at the origin. `None` without any cube.
    pub(crate) fn part(&self, root: usize, scale: impl Fn(Vec3) -> f32) -> Option<Self> {
        let mut pose = Vec::new();
        self.rest_pose(&mut pose);
        let placed = *pose.get(root)?;
        let (min, max) = self.bounds_of(root, placed)?;
        let size = max - min;
        let scale = scale(size);
        let pivot = placed.transform_point3(self.bones[root].pivot);
        let base = Vec3::new(min.x + size.x / 2.0, min.y, min.z + size.z / 2.0);
        // In the space of the cubes, before any turn.
        let shift = pivot - base - self.bones[root].pivot;
        let mut places: Vec<Option<usize>> = vec![None; self.bones.len()];
        let mut bones = Vec::new();
        for (index, bone) in self.bones.iter().enumerate().skip(root) {
            let parent = bone.parent.and_then(|parent| places[parent]);
            if index != root && parent.is_none() {
                continue;
            }
            places[index] = Some(bones.len());
            let mut bone = bone.clone();
            bone.pivot = (bone.pivot + shift) * scale;
            bone.parent = parent;
            if index == root {
                bone.rest = Quat::from_mat3a(&placed.matrix3);
            }
            bones.push(bone);
        }
        let cubes = self.cubes.iter().filter_map(|cube| {
            Some(Cube {
                bone: places[cube.bone]?,
                min: (cube.min + shift) * scale,
                max: (cube.max + shift) * scale,
                inflate: cube.inflate * scale,
                ..cube.clone()
            })
        });
        let mut part = Self {
            bones,
            cubes: cubes.collect(),
            skin: self.skin,
            over: None,
            motion: Motion::default(),
            texture_size: self.texture_size,
            density: self.density,
            attachments: Vec::new(),
            reach: Default::default(),
        };
        part.measure();
        Some(part)
    }

    /// Lowest and highest corners of the cubes of `bone` itself, `placed` by its matrix.
    pub fn bounds_of(&self, bone: usize, placed: Affine3A) -> Option<(Vec3, Vec3)> {
        let corners = (self.cubes.iter().filter(|cube| cube.bone == bone)).flat_map(|cube| {
            let (min, max) = (cube.min, cube.max);
            (0..8).map(move |i| {
                let pick = |bit: i32, low: f32, high: f32| if i & bit == 0 { low } else { high };
                let corner = Vec3::new(
                    pick(1, min.x, max.x),
                    pick(2, min.y, max.y),
                    pick(4, min.z, max.z),
                );
                placed.transform_point3(corner)
            })
        });
        corners.fold(None, |bounds, corner| {
            let (min, max) = bounds.unwrap_or((corner, corner));
            Some((min.min(corner), max.max(corner)))
        })
    }

    /// The box of the head, before its bone moves it.
    pub fn head_bounds(&self) -> Option<(Vec3, Vec3)> {
        self.bounds_of(self.attachment(AttachPoint::Head)?.bone, Affine3A::IDENTITY)
    }
}
