//! Where a sitting player gets up: where they sat down from while that place holds,
//! beside the chair otherwise, and never through a wall.

use super::{Game, MAX_REACH};
use crate::loader::ColumnLoader;
use glam::DVec3;
use strata_core::content::{CHAIR_SEAT, FormKind};
use strata_core::coords::BlockPos;
use strata_core::physics::{Aabb, HEIGHT, Solids, Terrain, WIDTH};
use strata_core::shape::Shape;

/// Floors looked for beside a chair, from one block over its own to one under.
const LIFTS: [f64; 3] = [1.0, 0.5, 0.0];
/// Middle of a sitting body above the floor, and what is slid from there to see whether
/// the way is open.
const MIDDLE: f64 = 1.0;
const PROBE: f64 = 0.2;

impl Game {
    /// `from` when a body still stands there, on a floor.
    pub(super) fn holds_standing(&self, loader: &ColumnLoader, from: DVec3) -> bool {
        let terrain = self.terrain(loader);
        let solid = |x, y, z| terrain.shape(x, y, z);
        let body = standing(from);
        !body.collides(&solid) && body.supported(1.0, &solid)
    }

    /// Whether the body of who sits on `chair` fits over it.
    pub(super) fn has_head_room(&self, loader: &ColumnLoader, chair: BlockPos) -> bool {
        let terrain = self.terrain(loader);
        let solid = |x, y, z| match BlockPos::new(x, y, z) == chair {
            true => Shape::Empty,
            false => terrain.shape(x, y, z),
        };
        !standing(seat(chair, 0.0)).collides(&solid)
    }

    /// Whether who sits on `chair` may go straight to `from`: near enough, no wall
    /// between.
    pub(super) fn reaches_from_seat(
        &self,
        loader: &ColumnLoader,
        chair: BlockPos,
        from: DVec3,
    ) -> bool {
        let terrain = self.terrain(loader);
        // Chairs along the way do not count, no more than for who walks between them.
        let solid = |x, y, z| match self.is_chair(loader, BlockPos::new(x, y, z)) {
            true => Shape::Empty,
            false => terrain.shape(x, y, z),
        };
        let (start, end) = (seat(chair, MIDDLE), from + DVec3::Y * MIDDLE);
        start.distance(end) <= MAX_REACH && is_open(start, end, &solid)
    }

    /// A free place with a floor around `chair`, else on it.
    pub(super) fn beside_chair(&self, loader: &ColumnLoader, chair: BlockPos) -> DVec3 {
        let terrain = self.terrain(loader);
        let solid = |x, y, z| terrain.shape(x, y, z);
        let sides = [
            (0, 1),
            (0, -1),
            (1, 0),
            (-1, 0),
            (1, 1),
            (1, -1),
            (-1, 1),
            (-1, -1),
        ];
        let dry = |feet: &DVec3| {
            let cell = feet.floor().as_ivec3();
            terrain.liquid(cell.x, cell.y, cell.z).is_none()
        };
        let beside = sides.into_iter().find_map(|(x, z)| {
            let cell = seat(chair, 0.0) + DVec3::new(f64::from(x), 0.0, f64::from(z));
            floor_at(cell, &solid)
                .filter(|feet| dry(feet) && self.reaches_from_seat(loader, chair, *feet))
        });
        beside.unwrap_or_else(|| {
            let on_seat = seat(chair, CHAIR_SEAT);
            let on_top = seat(chair, 1.0);
            let free = |feet: &DVec3| !standing(*feet).collides(&solid);
            ([on_seat, on_top].into_iter().find(free)).unwrap_or(on_seat)
        })
    }

    pub(super) fn is_chair(&self, loader: &ColumnLoader, pos: BlockPos) -> bool {
        (loader.block(pos).and_then(|block| self.rules.form(block)))
            .is_some_and(|form| form.kind == FormKind::Chair)
    }
}

/// The middle of the chair's cell, `height` above its floor.
pub(super) fn seat(chair: BlockPos, height: f64) -> DVec3 {
    let corner = DVec3::new(f64::from(chair.x), f64::from(chair.y), f64::from(chair.z));
    corner + DVec3::new(0.5, height, 0.5)
}

fn standing(feet: DVec3) -> Aabb {
    Aabb::standing(feet, WIDTH, HEIGHT)
}

fn floor_at(cell: DVec3, solid: &impl Solids) -> Option<DVec3> {
    LIFTS.into_iter().find_map(|lift| {
        let feet = cell + DVec3::Y * lift;
        let body = standing(feet);
        let depth = lift + 1.0;
        (!body.collides(solid) && body.supported(depth, solid))
            .then(|| feet + DVec3::Y * body.sweep(1, -depth, solid))
    })
}

pub(super) fn is_open(start: DVec3, end: DVec3, solid: &impl Solids) -> bool {
    let steps = (start.distance(end) / (PROBE / 2.0)).ceil().max(1.0) as u32;
    (0..=steps).all(|step| {
        let at = start.lerp(end, f64::from(step) / f64::from(steps));
        !Aabb::standing(at, PROBE, PROBE).collides(solid)
    })
}
