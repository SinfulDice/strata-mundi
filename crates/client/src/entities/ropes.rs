//! The rope between an animal on a leash and who holds it, or its post: straight when
//! taut, hanging otherwise.

use super::{ClientEntities, ClientEntity};
use crate::models::{ModelKind, ModelPlace, yaw_rotation};
use glam::{Affine3A, DVec3, Quat, Vec3};
use strata_core::content::{BlockId, Content};
use strata_core::coords::BlockPos;
use strata_protocol::{LeashEnd, LeashView};

const STRETCHES: usize = 10;
/// Where it is tied, over the bottom centre of the post.
const KNOT: f64 = 0.7;
/// Where it holds the animal: parts of its height and of its width.
const NECK: (f64, f64) = (0.75, 0.45);
/// How low the middle of a slack rope hangs, for each block to spare, and at most.
const SAG: (f64, f64) = (0.25, 0.8);

impl ClientEntities {
    /// Those within `reach` blocks of the `eyes`.
    pub fn ropes<'a>(
        &'a self,
        (eyes, reach): (DVec3, f64),
        hand: DVec3,
        content: &'a Content,
    ) -> impl Iterator<Item = (ModelKind, ModelPlace)> + 'a {
        (self.entities.values()).flat_map(move |entity| {
            let near = entity.pose().position.distance_squared(eyes) <= reach * reach;
            let leash = entity.leash().filter(|_| near);
            let rope = leash.and_then(|leash| entity.rope(leash, hand, content));
            rope.into_iter().flatten()
        })
    }

    /// Whether a right click on the post at `pos` ties or frees some animal.
    pub fn serves_as_post(&self, pos: BlockPos, block: BlockId, content: &Content) -> bool {
        (self.entities.values())
            .filter_map(ClientEntity::leash)
            .any(|leash| {
                let suits = content.leashes.get(&leash.item);
                let here = leash.end == LeashEnd::Yours || leash.end == LeashEnd::Post(pos);
                here && suits.is_some_and(|leash| leash.posts.contains(&block))
            })
    }
}

impl ClientEntity {
    fn leash(&self) -> Option<LeashView> {
        self.creature.as_ref()?.looks.leash
    }

    fn rope(
        &self,
        leash: LeashView,
        hand: DVec3,
        content: &Content,
    ) -> Option<impl Iterator<Item = (ModelKind, ModelPlace)> + use<>> {
        let length = content.leashes.get(&leash.item)?.length;
        let size = content.entities.get(self.kind)?.size;
        let scale = f64::from(self.creature.as_ref()?.puppet.scale());
        let pose = self.pose();
        let ahead = (yaw_rotation(pose.yaw) * Vec3::NEG_Z).as_dvec3();
        let neck = pose.position
            + DVec3::Y * (size.height * scale * NECK.0)
            + ahead * (size.width * scale * NECK.1);
        let held = match leash.end {
            LeashEnd::Yours => hand,
            LeashEnd::Post(at) => {
                DVec3::new(f64::from(at.x), f64::from(at.y), f64::from(at.z))
                    + DVec3::new(0.5, KNOT, 0.5)
            }
        };
        let sag = ((length - neck.distance(held)) * SAG.0).clamp(0.0, SAG.1);
        let point = move |index: usize| {
            let part = index as f64 / STRETCHES as f64;
            neck.lerp(held, part) - DVec3::Y * (sag * 4.0 * part * (1.0 - part))
        };
        Some((0..STRETCHES).filter_map(move |index| {
            let place = stretch(point(index), point(index + 1))?;
            Some((ModelKind::Rope(leash.item), place))
        }))
    }
}

/// From one point to the next.
fn stretch(from: DVec3, to: DVec3) -> Option<ModelPlace> {
    let way = (to - from).as_vec3();
    let length = way.length();
    let towards = way.try_normalize()?;
    let (yaw, pitch) = (towards.x.atan2(-towards.z), towards.y.asin());
    let turned = yaw_rotation(yaw) * Quat::from_rotation_x(pitch);
    Some(ModelPlace {
        origin: from,
        matrix: Affine3A::from_scale_rotation_translation(
            Vec3::new(1.0, 1.0, length),
            turned,
            Vec3::ZERO,
        ),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_stretch_joins_two_points() {
        let (from, to) = (DVec3::new(1.0, 2.0, 3.0), DVec3::new(0.5, 3.0, 5.0));
        let place = stretch(from, to).map(|place| {
            let end = place.matrix.transform_point3(Vec3::NEG_Z);
            place.origin + end.as_dvec3()
        });
        assert!(place.is_some_and(|end| end.distance(to) < 1e-5));
        assert!(stretch(from, from).is_none());
    }
}
