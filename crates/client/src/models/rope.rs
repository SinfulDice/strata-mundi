//! The rope of a leash, in stretches.

use super::{ModelMesh, mesh_between};
use glam::Vec3;
use std::collections::BTreeMap;
use strata_core::content::{Content, ItemId};

/// Half its thickness, in blocks.
const HALF: f32 = 0.35 / 16.0;

pub(super) fn rope_meshes(content: &Content) -> BTreeMap<ItemId, ModelMesh> {
    let stretch = (Vec3::new(-HALF, -HALF, -1.0), Vec3::new(HALF, HALF, 0.0));
    let mesh = |texture: u32| mesh_between(&[stretch], [texture; 6], 1.0);
    (content.leashes.iter())
        .map(|(&item, leash)| (item, mesh(u32::from(leash.texture.0))))
        .collect()
}
