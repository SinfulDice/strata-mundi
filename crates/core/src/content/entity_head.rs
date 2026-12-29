//! The head of a creature, which may stick out of its collision box: what is seen of it may
//! be aimed at.

use super::entity::EntityType;
use crate::physics::Aabb;
use crate::rig::{AttachPoint, Rig};
use glam::{DVec3, Vec3};

/// Around the cubes of the head of a model at rest, facing -Z.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct HeadBox {
    min: Vec3,
    max: Vec3,
}

impl HeadBox {
    /// `None` for a model without a head.
    pub(super) fn of(rig: &Rig) -> Option<Self> {
        let bone = rig.attachment(AttachPoint::Head)?.bone;
        let mut pose = Vec::new();
        rig.rest_pose(&mut pose);
        let turned = pose.get(bone)?;
        let corners = (rig.cubes.iter())
            .filter(|cube| cube.bone == bone)
            .flat_map(|cube| {
                let sides = [cube.min, cube.max];
                (0..8).map(move |i| {
                    Vec3::new(sides[i & 1].x, sides[i >> 1 & 1].y, sides[i >> 2 & 1].z)
                })
            })
            .map(|corner| turned.transform_point3(corner));
        corners.fold(None, |head: Option<Self>, corner| {
            let (min, max) = head.map_or((corner, corner), |head| (head.min, head.max));
            Some(Self {
                min: min.min(corner),
                max: max.max(corner),
            })
        })
    }

    fn standing(&self, feet: DVec3, yaw: f32, scale: f64) -> Aabb {
        let (sin, cos) = f64::from(yaw).sin_cos();
        let (min, max) = (self.min.as_dvec3() * scale, self.max.as_dvec3() * scale);
        let corners = [
            (min.x, min.z),
            (min.x, max.z),
            (max.x, min.z),
            (max.x, max.z),
        ]
        .map(|(x, z)| DVec3::new(x * cos - z * sin, 0.0, x * sin + z * cos));
        let low = corners.into_iter().fold(DVec3::INFINITY, DVec3::min);
        let high = corners.into_iter().fold(DVec3::NEG_INFINITY, DVec3::max);
        Aabb {
            min: feet + low.with_y(min.y),
            max: feet + high.with_y(max.y),
        }
    }
}

impl EntityType {
    /// What may be aimed at of one standing on `feet`: its box, and its head.
    pub fn aimed_boxes(
        &self,
        feet: DVec3,
        yaw: f32,
        scale: f64,
    ) -> impl Iterator<Item = Aabb> + use<> {
        let body = Aabb::standing(feet, self.size.width * scale, self.size.height * scale);
        let head = self.head.map(|head| head.standing(feet, yaw, scale));
        std::iter::once(body).chain(head)
    }
}

#[cfg(test)]
#[allow(clippy::unwrap_used)]
mod tests {
    use super::*;
    use std::f32::consts::FRAC_PI_2;

    #[test]
    fn the_head_goes_ahead_whichever_way_the_creature_faces() {
        let head = HeadBox {
            min: Vec3::new(-0.2, 0.5, -0.9),
            max: Vec3::new(0.2, 0.9, -0.4),
        };
        let north = head.standing(DVec3::ZERO, 0.0, 1.0);
        assert!((north.min.z + 0.9).abs() < 1e-6 && (north.max.z + 0.4).abs() < 1e-6);
        let east = head.standing(DVec3::X * 10.0, FRAC_PI_2, 0.5);
        assert!((east.max.x - 10.45).abs() < 1e-6 && (east.min.x - 10.2).abs() < 1e-6);
        assert!((east.min.y - 0.25).abs() < 1e-6 && (east.max.z - 0.1).abs() < 1e-6);
    }
}
