//! Creatures: animals and monsters with an articulated model (`strata_core::rig`). Each
//! image, those in view are gathered into one `CreatureFrame`; the renderer sends it to
//! the card and draws every creature of a rig in one call.

mod cadence;
mod frame;
mod puppet;

pub use cadence::{AnimationQuality, Refresh};
pub use frame::{Batch, BoneRows, CreatureFrame, CreatureInstance, Layer, MAX_BONES_DRAWN};
pub use puppet::{Posing, Puppet};

use crate::camera::Camera;
use crate::render::Frustum;
use crate::settings::GraphicsSettings;
use glam::{DVec3, Vec3};
use strata_core::content::Content;
use strata_core::rig::Reach;

/// From where and how the creatures are seen.
pub struct CreatureView<'a> {
    pub content: &'a Content,
    pub camera: &'a Camera,
    /// Width of the image over its height.
    pub aspect: f32,
    /// Blocks past which none is drawn.
    pub distance: f32,
    pub quality: AnimationQuality,
}

impl<'a> CreatureView<'a> {
    pub fn new(
        content: &'a Content,
        camera: &'a Camera,
        size: (u32, u32),
        graphics: &GraphicsSettings,
    ) -> Self {
        Self {
            content,
            camera,
            aspect: size.0 as f32 / size.1.max(1) as f32,
            distance: graphics.creature_distance as f32,
            quality: graphics.animation_quality,
        }
    }

    pub(crate) fn culling(&self) -> Culling<'a> {
        let projection = self.camera.view_projection(self.aspect);
        Culling {
            camera: self.camera,
            frustum: Frustum::from_view_projection(projection),
            distance: self.distance,
        }
    }
}

pub(crate) struct Culling<'a> {
    camera: &'a Camera,
    frustum: Frustum,
    distance: f32,
}

impl Culling<'_> {
    /// Blocks to a creature standing at `position`, `None` when it cannot be seen.
    pub fn distance(&self, position: DVec3, reach: Reach) -> Option<f32> {
        let feet = self.camera.relative(position);
        let distance = feet.length();
        let low = feet + Vec3::new(-reach.radius, reach.bottom, -reach.radius);
        let high = feet + Vec3::new(reach.radius, reach.top, reach.radius);
        let seen = distance <= self.distance && self.frustum.intersects_box(low, high);
        seen.then_some(distance)
    }
}

#[cfg(test)]
mod tests;
