//! Where the world is seen from: the eyes, or a camera kept behind or before the player,
//! drawn closer by walls. Aiming always goes from the eyes.

use crate::camera::Camera;
use glam::{DVec3, IVec3};
use serde::{Deserialize, Serialize};
use strata_core::physics::{Aabb, Solids};
use strata_core::raycast::ray_box;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum ViewMode {
    #[default]
    First,
    /// From behind, looking where the player does.
    Behind,
    /// From the front, looking at the player.
    Front,
}

impl ViewMode {
    pub const ALL: [ViewMode; 3] = [Self::First, Self::Behind, Self::Front];

    pub const fn id(self) -> &'static str {
        match self {
            Self::First => "first",
            Self::Behind => "behind",
            Self::Front => "front",
        }
    }

    pub fn next(self) -> Self {
        match self {
            Self::First => Self::Behind,
            Self::Behind => Self::Front,
            Self::Front => Self::First,
        }
    }
}

impl std::str::FromStr for ViewMode {
    type Err = String;

    fn from_str(text: &str) -> Result<Self, String> {
        let found = Self::ALL.into_iter().find(|mode| mode.id() == text);
        found.ok_or_else(|| {
            let names = Self::ALL.map(Self::id).join(", ");
            format!("unknown view `{text}` (expected one of: {names})")
        })
    }
}

/// Room kept around the camera, more than the near plane needs at any field of view.
const MARGIN: f64 = 0.2;
/// The camera starts coming closer when a wall is this near its path. Floors and ceilings
/// do not count: in a passage, one is always near.
const WIDE_MARGIN: DVec3 = DVec3::new(0.45, MARGIN, 0.45);
/// How much closer than it must, at most (share of the free distance).
const EARLY: f64 = 0.7;
/// Speeds towards the player and away from them (per second).
const CLOSER: f64 = 14.0;
const FARTHER: f64 = 5.0;
/// Nearer to the eyes, or to the middle of the body, than the first of each, the body would
/// fill the screen: it is not drawn, until the camera is past the second.
const FROM_EYES: (f64, f64) = (0.65, 0.8);
const FROM_MIDDLE: (f64, f64) = (0.4, 0.5);
/// Height of the body, hair and helmet included.
const BODY_HEIGHT: f64 = 2.0;

/// Whether `camera` is too near a body standing at `feet` to show it; `before`: it was.
pub fn body_hides(camera: &Camera, eyes: &Camera, feet: DVec3, before: bool) -> bool {
    let limit = |(near, far): (f64, f64)| if before { far } else { near };
    let from_feet = camera.position - feet;
    let in_body = (0.0..BODY_HEIGHT).contains(&from_feet.y)
        && from_feet.with_y(0.0).length() < limit(FROM_MIDDLE);
    in_body || camera.position.distance(eyes.position) < limit(FROM_EYES)
}

#[derive(Debug, Clone, Default)]
pub struct ViewCamera {
    mode: ViewMode,
    /// From the eyes, eased.
    distance: f64,
}

impl ViewCamera {
    /// The camera showing `mode` for a player looking through `eyes`, `wanted` blocks away
    /// at most.
    pub fn place(
        &mut self,
        eyes: &Camera,
        (mode, wanted): (ViewMode, f64),
        dt: f32,
        solids: &impl Solids,
    ) -> Camera {
        if mode == ViewMode::First {
            *self = Self::default();
            return eyes.clone();
        }
        let mut camera = eyes.clone();
        if mode == ViewMode::Front {
            camera.rotate(std::f32::consts::PI, 0.0);
            camera.pitch = -eyes.pitch;
        }
        let away = -camera.forward().as_dvec3().normalize();
        let pivot = free_pivot(eyes.position, solids);
        let free = clear_distance(pivot, away, (DVec3::splat(MARGIN), wanted), solids);
        let wide = clear_distance(pivot, away, (WIDE_MARGIN, wanted), solids);
        let target = wide.clamp(free * EARLY, free);
        if self.mode != mode {
            (self.mode, self.distance) = (mode, target);
        }
        let speed = if target < self.distance {
            CLOSER
        } else {
            FARTHER
        };
        let blend = 1.0 - (-speed * f64::from(dt)).exp();
        self.distance = (self.distance + (target - self.distance) * blend).min(free);
        camera.position = pivot + away * self.distance;
        camera
    }

    /// `place` once settled, for captures.
    pub fn settled(eyes: &Camera, view: (ViewMode, f64), solids: &impl Solids) -> Camera {
        Self::default().place(eyes, view, 0.0, solids)
    }
}

/// The eyes, lowered when a ceiling or raised when a floor is closer than the margin; half
/// way when both are.
fn free_pivot(eyes: DVec3, solids: &impl Solids) -> DVec3 {
    let half = MARGIN - 1e-6;
    let near = Aabb {
        min: eyes - half,
        max: eyes + half,
    };
    let (mut lowest, mut highest) = (f64::NEG_INFINITY, f64::INFINITY);
    let (low, high) = (near.min.floor().as_ivec3(), near.max.floor().as_ivec3());
    for (x, y, z) in cells(low, high) {
        let corner = DVec3::new(x.into(), y.into(), z.into());
        for cuboid in solids.at(x, y, z).boxes() {
            let (min, max) = cuboid.bounds();
            let (min, max) = (corner + DVec3::from(min), corner + DVec3::from(max));
            if !(min.cmplt(near.max) & near.min.cmplt(max)).all() {
                continue;
            }
            if min.y >= eyes.y {
                highest = highest.min(min.y - MARGIN);
            } else if max.y <= eyes.y {
                lowest = lowest.max(max.y + MARGIN);
            }
        }
    }
    let y = if lowest > highest {
        f64::midpoint(lowest, highest)
    } else {
        eyes.y.clamp(lowest, highest)
    };
    eyes.with_y(y)
}

fn cells(low: IVec3, high: IVec3) -> impl Iterator<Item = (i32, i32, i32)> {
    (low.x..=high.x).flat_map(move |x| {
        (low.y..=high.y).flat_map(move |y| (low.z..=high.z).map(move |z| (x, y, z)))
    })
}

/// How far a box `margin` around `from` goes along `direction` before touching a block,
/// `reach` at most. What it touches from the start only stops it when going deeper.
fn clear_distance(
    from: DVec3,
    direction: DVec3,
    (margin, reach): (DVec3, f64),
    solids: &impl Solids,
) -> f64 {
    let end = from + direction * reach;
    let low = (from.min(end) - margin).floor().as_ivec3();
    let high = (from.max(end) + margin).floor().as_ivec3();
    let mut clear = reach;
    for (x, y, z) in cells(low, high) {
        let corner = DVec3::new(x.into(), y.into(), z.into());
        for cuboid in solids.at(x, y, z).boxes() {
            let (min, max) = cuboid.bounds();
            let min = corner + DVec3::from(min) - margin;
            let max = corner + DVec3::from(max) + margin;
            let entry = if (min.cmplt(from) & from.cmplt(max)).all() {
                heads_for(from, direction, min + margin, max - margin)
            } else {
                ray_box(from, direction, min, max, clear)
            };
            clear = entry.map_or(clear, |entry| clear.min(entry));
        }
    }
    clear
}

/// Already within the margin of the block from `min` to `max`: stopped at once if heading
/// for it, free otherwise.
fn heads_for(from: DVec3, direction: DVec3, min: DVec3, max: DVec3) -> Option<f64> {
    ray_box(from, direction, min, max, f64::MAX).map(|_| 0.0)
}

#[cfg(test)]
#[path = "view_camera_tests.rs"]
mod tests;
