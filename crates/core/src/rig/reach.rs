//! How far a rig goes from its feet whatever it plays, to know if it can be on screen.

use super::Rig;
use super::motion::Span;
use glam::{Affine3A, Mat3A, Vec3, Vec3A};

/// An upright cylinder around the feet, in blocks: it holds the model whatever its yaw.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct Reach {
    pub radius: f32,
    pub bottom: f32,
    pub top: f32,
}

impl Reach {
    /// What holds both.
    pub fn union(self, other: Self) -> Self {
        Self {
            radius: self.radius.max(other.radius),
            bottom: self.bottom.min(other.bottom),
            top: self.top.max(other.top),
        }
    }

    /// With `margin` blocks more on every side.
    pub fn grown(self, margin: f32) -> Self {
        Self {
            radius: self.radius + margin,
            bottom: self.bottom - margin,
            top: self.top + margin,
        }
    }

    /// Of the same model drawn `scale` times as large.
    pub fn scaled(self, scale: f32) -> Self {
        Self {
            radius: self.radius * scale,
            bottom: self.bottom * scale,
            top: self.top * scale,
        }
    }
}

/// The box of slides along the axes of a parent turned by `turn`, in the model's own.
fn turned(span: Span, turn: Mat3A) -> Span {
    let absolute = Mat3A::from_cols(turn.x_axis.abs(), turn.y_axis.abs(), turn.z_axis.abs());
    let center = turn * Vec3A::from((span.low + span.high) / 2.0);
    let half = absolute * Vec3A::from((span.high - span.low) / 2.0);
    Span {
        low: (center - half).into(),
        high: (center + half).into(),
        ..span
    }
}

/// Where a point can be: a ball, anywhere along a slide.
#[derive(Clone, Copy)]
struct Place {
    center: Vec3,
    radius: f32,
    low: Vec3,
    high: Vec3,
}

impl Place {
    fn at(center: Vec3, radius: f32) -> Self {
        Self {
            center,
            radius,
            low: Vec3::ZERO,
            high: Vec3::ZERO,
        }
    }

    /// Every place once turned around `pivot`, then slid.
    fn moved(self, pivot: Vec3, span: &Span) -> Self {
        let center = self.center + (self.low + self.high) / 2.0;
        let radius = self.radius + (self.high - self.low).length() / 2.0;
        let distance = center.distance(pivot);
        let half = (span.angle / 2.0).min(std::f32::consts::FRAC_PI_2);
        let swept = radius + 2.0 * distance * half.sin();
        // A wide turn is better held by a ball around the pivot.
        let held = if swept <= radius + distance {
            Self::at(center, swept)
        } else {
            Self::at(pivot, radius + distance)
        };
        Self {
            low: span.low,
            high: span.high,
            ..held
        }
    }
}

/// Follows each corner of the cubes from its bone up to the root, every bone turned as far
/// as its animation can.
pub(super) fn reach(rig: &Rig, dying: bool) -> Reach {
    let mut rest: Vec<Affine3A> = Vec::with_capacity(rig.bones.len());
    rig.rest_pose(&mut rest);
    let pivots: Vec<Vec3> = (rig.bones.iter().zip(&rest))
        .map(|(bone, place)| place.transform_point3(bone.pivot))
        .collect();
    let spans: Vec<_> = (0..rig.bones.len())
        .map(|bone| {
            let parent = rig.bones[bone].parent;
            let turn = parent.map_or(Mat3A::IDENTITY, |parent| rest[parent].matrix3);
            turned(rig.motion.span(bone, dying), turn)
        })
        .collect();
    let mut corners = rig.cubes.iter().flat_map(|cube| {
        let (min, max) = cube.bounds();
        (0..8).map(move |i| {
            let side = |bit: i32, low: f32, high: f32| if i & bit == 0 { low } else { high };
            let (x, y) = (side(1, min.x, max.x), side(2, min.y, max.y));
            (cube.bone, Vec3::new(x, y, side(4, min.z, max.z)))
        })
    });
    let first = Reach {
        radius: 0.0,
        bottom: f32::INFINITY,
        top: f32::NEG_INFINITY,
    };
    let reach = corners.try_fold(first, |reach, (cube_bone, corner)| {
        let mut place = Place::at(rest.get(cube_bone)?.transform_point3(corner), 0.0);
        let mut next = Some(cube_bone);
        while let Some(bone) = next {
            place = place.moved(pivots[bone], &spans[bone]);
            next = rig.bones[bone].parent;
        }
        let (low, high) = (place.center + place.low, place.center + place.high);
        let farthest = low.abs().max(high.abs());
        Some(Reach {
            radius: reach
                .radius
                .max(farthest.x.hypot(farthest.z) + place.radius),
            bottom: reach.bottom.min(low.y - place.radius),
            top: reach.top.max(high.y + place.radius),
        })
    });
    reach.filter(|r| r.top >= r.bottom).unwrap_or_default()
}
