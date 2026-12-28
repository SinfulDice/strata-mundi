//! Which block the player is looking at: voxel traversal (Amanatides & Woo) that visits
//! every block crossed by the ray, in order, so it never skips a corner.

use crate::content::{Face, HitBox, HitShape};
use crate::coords::BlockPos;
use crate::physics::Terrain;
use crate::shape::Shape;
use glam::DVec3;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct RayHit {
    pub block: BlockPos,
    /// Face of `block` the ray entered through: where a placed block goes.
    pub face: Face,
    /// Where on `block`, in sixteenths from its west, down and north sides.
    pub at: [u8; 3],
}

impl RayHit {
    /// A hit in the middle of `face`.
    pub const fn middle(block: BlockPos, face: Face) -> Self {
        let at = match face {
            Face::Up => [8, 16, 8],
            Face::Down => [8, 0, 8],
            Face::North => [8, 8, 0],
            Face::South => [8, 8, 16],
            Face::East => [16, 8, 8],
            Face::West => [0, 8, 8],
        };
        Self { block, face, at }
    }
}

/// First block within `reach` whose hit box (given by `hit_box`) the ray crosses. In the
/// cell it starts from, only what lies ahead of a block that leaves room there counts.
pub fn raycast<S: Into<HitShape>>(
    origin: DVec3,
    direction: DVec3,
    reach: f64,
    mut hit_box: impl FnMut(BlockPos) -> Option<S>,
) -> Option<RayHit> {
    if !origin.is_finite() || !reach.is_finite() {
        return None;
    }
    let direction = direction.try_normalize()?;
    let mut cell = origin.floor().as_ivec3();
    let step = direction.signum().as_ivec3();
    let next_boundary = |o: f64, c: i32, d: f64| {
        if d > 0.0 {
            f64::from(c + 1) - o
        } else {
            o - f64::from(c)
        }
    };
    let axes = [0, 1, 2];
    let mut t_max = axes.map(|i| {
        let d = direction[i];
        if d == 0.0 {
            f64::INFINITY
        } else {
            next_boundary(origin[i], cell[i], d) / d.abs()
        }
    });
    let t_delta = axes.map(|i| {
        if direction[i] == 0.0 {
            f64::INFINITY
        } else {
            1.0 / direction[i].abs()
        }
    });
    let mut face = None;
    let mut entered = 0.0;
    loop {
        let pos = BlockPos::new(cell.x, cell.y, cell.z);
        if let Some(shape) = hit_box(pos).map(Into::into) {
            let entry = if shape.is_full() {
                face.map(|face| (entered, face))
            } else {
                (shape.boxes())
                    .filter_map(|part| box_entry(origin, direction, pos, part, reach))
                    .min_by(|a, b| a.0.total_cmp(&b.0))
            };
            if let Some((distance, face)) = entry {
                let at = sixteenths(origin + direction * distance, pos);
                return Some(RayHit {
                    block: pos,
                    face,
                    at,
                });
            }
        }
        let axis = (0..3)
            .min_by(|&a, &b| t_max[a].total_cmp(&t_max[b]))
            .unwrap_or(0);
        if t_max[axis] > reach {
            return None;
        }
        cell[axis] += step[axis];
        entered = t_max[axis];
        t_max[axis] += t_delta[axis];
        face = Some(entered_face(axis, step[axis]));
    }
}

/// Point of `block`, in sixteenths.
fn sixteenths(point: DVec3, block: BlockPos) -> [u8; 3] {
    let corner = [block.x, block.y, block.z].map(f64::from);
    std::array::from_fn(|i| ((point[i] - corner[i]) * 16.0).round().clamp(0.0, 16.0) as u8)
}

/// Slab test: how far and through which face the ray enters `shape` placed in `block`, if it
/// does within `reach`.
fn box_entry(
    origin: DVec3,
    direction: DVec3,
    block: BlockPos,
    shape: HitBox,
    reach: f64,
) -> Option<(f64, Face)> {
    let corner = DVec3::new(f64::from(block.x), f64::from(block.y), f64::from(block.z));
    let min = corner + DVec3::from(shape.min);
    let max = corner + DVec3::from(shape.max);
    let (near, axis) = slab(origin, direction, min, max)?;
    (near <= reach).then(|| (near, entered_face(axis, direction[axis].signum() as i32)))
}

/// Distance along the ray (`direction` of length 1) to where it enters the box from `min`
/// to `max`, if it does within `reach`; 0 from inside.
pub fn ray_box(origin: DVec3, direction: DVec3, min: DVec3, max: DVec3, reach: f64) -> Option<f64> {
    let inside = (0..3).all(|i| (min[i]..=max[i]).contains(&origin[i]));
    if inside {
        return Some(0.0);
    }
    slab(origin, direction, min, max)
        .map(|(near, _)| near)
        .filter(|&near| near <= reach)
}

/// Whether something that stops bodies lies between two places. Fences and walls count from
/// the ground to the top of their barrier: nothing slips between two rails.
pub fn is_barred(terrain: &impl Terrain, from: DVec3, to: DVec3) -> bool {
    let line = to - from;
    let (length, mut barred) = (line.length(), false);
    let crosses = |pos: BlockPos, shape: Shape| {
        let corner = DVec3::new(f64::from(pos.x), f64::from(pos.y), f64::from(pos.z));
        shape.barrier().any(|cuboid| {
            let (mut min, max) = cuboid.bounds();
            if shape.overflows() {
                min[1] = 0.0;
            }
            let (min, max) = (corner + DVec3::from(min), corner + DVec3::from(max));
            slab(from, line / length, min, max).is_some_and(|(near, _)| near <= length)
        })
    };
    raycast(from, line, length, |pos| {
        let below = BlockPos::new(pos.x, pos.y - 1, pos.z);
        let [here, under] = [pos, below].map(|pos| terrain.shape(pos.x, pos.y, pos.z));
        barred |= crosses(pos, here) || under.overflows() && crosses(below, under);
        barred.then_some(HitBox::FULL)
    });
    barred
}

/// Entry distance and axis of the ray into a box, if ahead.
fn slab(origin: DVec3, direction: DVec3, min: DVec3, max: DVec3) -> Option<(f64, usize)> {
    let (mut near, mut far, mut axis) = (f64::NEG_INFINITY, f64::INFINITY, 0);
    for i in 0..3 {
        let d = direction[i];
        if d == 0.0 {
            if origin[i] < min[i] || origin[i] > max[i] {
                return None;
            }
            continue;
        }
        let (a, b) = ((min[i] - origin[i]) / d, (max[i] - origin[i]) / d);
        let (enter, exit) = (a.min(b), a.max(b));
        if enter > near {
            (near, axis) = (enter, i);
        }
        far = far.min(exit);
    }
    (near <= far && near >= 0.0).then_some((near, axis))
}

/// Moving +X enters the next block through its west face, and so on.
fn entered_face(axis: usize, step: i32) -> Face {
    match (axis, step > 0) {
        (0, true) => Face::West,
        (0, false) => Face::East,
        (1, true) => Face::Down,
        (1, false) => Face::Up,
        (_, true) => Face::North,
        (_, false) => Face::South,
    }
}

impl Face {
    /// Unit offset toward the neighbour on this side.
    pub const fn offset(self) -> (i32, i32, i32) {
        match self {
            Self::Up => (0, 1, 0),
            Self::Down => (0, -1, 0),
            Self::North => (0, 0, -1),
            Self::South => (0, 0, 1),
            Self::East => (1, 0, 0),
            Self::West => (-1, 0, 0),
        }
    }
}

impl BlockPos {
    pub const fn neighbour(self, face: Face) -> Self {
        let (dx, dy, dz) = face.offset();
        Self::new(self.x + dx, self.y + dy, self.z + dz)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn hit(origin: DVec3, direction: DVec3, target: BlockPos) -> Option<RayHit> {
        raycast(origin, direction, 6.0, |pos| {
            (pos == target).then_some(HitBox::FULL)
        })
    }

    fn plant_at(target: BlockPos) -> impl FnMut(BlockPos) -> Option<HitBox> {
        move |pos| (pos == target).then_some(HitBox::PLANT)
    }

    #[test]
    fn plants_are_hit_through_their_smaller_box() {
        let plant = BlockPos::new(3, 0, 0);
        let result = raycast(DVec3::new(0.5, 0.5, 0.5), DVec3::X, 6.0, plant_at(plant));
        assert_eq!(result.map(|r| (r.block, r.face)), Some((plant, Face::West)));
        let from_above = raycast(
            DVec3::new(3.5, 2.5, 0.5),
            DVec3::NEG_Y,
            6.0,
            plant_at(plant),
        );
        assert_eq!(from_above.map(|r| r.face), Some(Face::Up));
    }

    #[test]
    fn rays_slip_past_the_edges_and_top_of_plants() {
        let plant = BlockPos::new(3, 0, 0);
        let edge = raycast(DVec3::new(0.5, 0.5, 0.05), DVec3::X, 6.0, plant_at(plant));
        assert_eq!(edge, None, "close to the block's side, outside the plant");
        let top = raycast(DVec3::new(0.5, 0.9, 0.5), DVec3::X, 6.0, plant_at(plant));
        assert_eq!(top, None, "above the plant's top");
    }

    #[test]
    fn hits_the_block_in_front_through_the_facing_side() {
        let target = BlockPos::new(3, 0, 0);
        let result = hit(DVec3::new(0.5, 0.5, 0.5), DVec3::X, target);
        assert_eq!(
            result.map(|r| (r.block, r.face)),
            Some((target, Face::West))
        );
        assert_eq!(target.neighbour(Face::West), BlockPos::new(2, 0, 0));
    }

    #[test]
    fn crosses_column_borders_in_negative_coordinates() {
        let target = BlockPos::new(-17, 64, -1);
        let result = hit(DVec3::new(-14.5, 64.5, -0.5), DVec3::NEG_X, target);
        assert_eq!(
            result.map(|r| (r.block, r.face)),
            Some((target, Face::East))
        );
        let border = BlockPos::new(16, 70, 15);
        let result = hit(DVec3::new(15.5, 70.5, 15.5), DVec3::X, border);
        assert_eq!(result.map(|r| r.block), Some(border));
    }

    #[test]
    fn the_nearest_part_of_a_shape_is_hit() {
        let stairs = crate::shape::Shape::Octants(0b0011_1111);
        let target = BlockPos::new(0, 0, 0);
        let aim = |z: f64, y: f64| {
            raycast(DVec3::new(0.5, y, z), DVec3::NEG_Z, 6.0, |pos| {
                (pos == target).then_some(HitShape::Shape(stairs))
            })
        };
        assert_eq!(
            aim(3.5, 0.25).map(|r| r.at),
            Some([8, 4, 16]),
            "the first riser"
        );
        assert_eq!(
            aim(3.5, 0.75).map(|r| r.at),
            Some([8, 12, 8]),
            "the second one"
        );
    }

    #[test]
    fn a_partial_block_in_the_cell_of_the_eyes_is_hit_ahead_only() {
        let here = BlockPos::new(0, 0, 0);
        let door = crate::shape::Shape::Model(crate::shape::Model::Panel(Face::East));
        let aim = |origin: DVec3, direction: DVec3| {
            raycast(origin, direction, 6.0, |pos| {
                (pos == here).then_some(HitShape::Shape(door))
            })
        };
        let middle = DVec3::splat(0.5);
        let ahead = aim(middle, DVec3::X).map(|r| (r.block, r.face));
        assert_eq!(ahead, Some((here, Face::West)), "its inner side");
        assert_eq!(aim(middle, DVec3::NEG_X), None, "it is behind");
        let inside = DVec3::new(0.9, 0.5, 0.5);
        assert_eq!(aim(inside, DVec3::X), None, "eyes in the board");
    }

    #[test]
    fn looking_down_hits_the_top_face() {
        let target = BlockPos::new(0, 10, 0);
        let result = hit(DVec3::new(0.5, 12.62, 0.5), DVec3::NEG_Y, target);
        assert_eq!(result.map(|r| r.face), Some(Face::Up));
    }

    #[test]
    fn nothing_beyond_reach_and_not_the_block_we_stand_in() {
        assert_eq!(
            hit(DVec3::new(0.5, 0.5, 0.5), DVec3::X, BlockPos::new(9, 0, 0)),
            None
        );
        assert_eq!(
            hit(DVec3::new(0.5, 0.5, 0.5), DVec3::X, BlockPos::new(0, 0, 0)),
            None
        );
    }

    #[test]
    fn diagonal_rays_do_not_slip_between_blocks() {
        let target = BlockPos::new(2, 2, 0);
        let result = hit(DVec3::new(0.5, 0.5, 0.5), DVec3::new(1.0, 1.0, 0.0), target);
        assert_eq!(result.map(|r| r.block), Some(target));
    }
}
