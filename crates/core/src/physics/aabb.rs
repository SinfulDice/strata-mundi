use super::Solids;
use crate::coords::BlockPos;
use crate::shape::Shape;
use glam::DVec3;

const EPSILON: f64 = 1e-7;

/// Axis-aligned box in world coordinates.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Aabb {
    pub min: DVec3,
    pub max: DVec3,
}

impl Aabb {
    /// Box of `width` × `height` standing on `feet` (bottom centre).
    pub fn standing(feet: DVec3, width: f64, height: f64) -> Self {
        let half = width / 2.0;
        Self {
            min: DVec3::new(feet.x - half, feet.y, feet.z - half),
            max: DVec3::new(feet.x + half, feet.y + height, feet.z + half),
        }
    }

    /// Strict overlap: boxes that only touch do not overlap.
    pub fn overlaps(&self, other: &Aabb) -> bool {
        (0..3).all(|i| self.min[i] < other.max[i] && other.min[i] < self.max[i])
    }

    /// Whether the block at `pos`, of this shape, would stop a body in the box (a wall
    /// does above its cell too).
    pub fn overlaps_shape(&self, pos: BlockPos, shape: Shape) -> bool {
        let corner = DVec3::new(f64::from(pos.x), f64::from(pos.y), f64::from(pos.z));
        shape.barrier().any(|cuboid| {
            let (min, max) = cuboid.bounds();
            let block = Self {
                min: corner + DVec3::from_array(min),
                max: corner + DVec3::from_array(max),
            };
            self.overlaps(&block)
        })
    }

    pub fn translated(self, offset: DVec3) -> Self {
        Self {
            min: self.min + offset,
            max: self.max + offset,
        }
    }

    /// Block coordinates the box overlaps on `axis` (touching faces excluded).
    pub(super) fn cells(&self, axis: usize) -> std::ops::RangeInclusive<i32> {
        (self.min[axis] + EPSILON).floor() as i32..=(self.max[axis] - EPSILON).floor() as i32
    }

    /// How far the box can move by `distance` along `axis` before touching a block.
    pub fn sweep(&self, axis: usize, distance: f64, solid: &impl Solids) -> f64 {
        if distance == 0.0 {
            return 0.0;
        }
        let mut swept = *self;
        if distance > 0.0 {
            swept.max[axis] += distance + 2.0 * EPSILON;
        } else {
            swept.min[axis] += distance - 2.0 * EPSILON;
        }
        let mut allowed = distance;
        swept.each_box(solid, |block| {
            let beside = (0..3)
                .filter(|&i| i != axis)
                .all(|i| self.touches_along(&block, i));
            let ahead = if distance > 0.0 {
                block.min[axis] >= self.max[axis] - EPSILON
            } else {
                block.max[axis] <= self.min[axis] + EPSILON
            };
            if beside && ahead {
                allowed = if distance > 0.0 {
                    allowed.min(block.min[axis] - self.max[axis])
                } else {
                    allowed.max(block.max[axis] - self.min[axis])
                };
            }
            false
        });
        allowed
    }

    /// Overlap along one axis, a hair of contact not counted.
    fn touches_along(&self, other: &Aabb, axis: usize) -> bool {
        self.min[axis] + EPSILON < other.max[axis] && other.min[axis] < self.max[axis] - EPSILON
    }

    /// Overlap, a hair of contact not counted.
    pub(super) fn meets(&self, other: &Aabb) -> bool {
        (0..3).all(|axis| self.touches_along(other, axis))
    }

    /// Shows `visit` every box of the blocks in the cells the box overlaps, and of those
    /// beneath that reach above their cell (walls), until it answers `true`.
    pub(super) fn each_box(
        &self,
        solid: &impl Solids,
        mut visit: impl FnMut(Aabb) -> bool,
    ) -> bool {
        let rows = self.cells(1);
        let below = *rows.start() - 1;
        for x in self.cells(0) {
            for z in self.cells(2) {
                for y in below..=*rows.end() {
                    let shape = solid.at(x, y, z);
                    if shape.is_empty() || (y == below && !shape.overflows()) {
                        continue;
                    }
                    let corner = DVec3::new(f64::from(x), f64::from(y), f64::from(z));
                    if shape.is_full() {
                        if visit(Aabb {
                            min: corner,
                            max: corner + 1.0,
                        }) {
                            return true;
                        }
                        continue;
                    }
                    for cuboid in shape.barrier() {
                        let (min, max) = cuboid.bounds();
                        if visit(Aabb {
                            min: corner + DVec3::from(min),
                            max: corner + DVec3::from(max),
                        }) {
                            return true;
                        }
                    }
                }
            }
        }
        false
    }

    /// Whether the box overlaps any block.
    pub fn collides(&self, solid: &impl Solids) -> bool {
        self.each_box(solid, |block| self.meets(&block))
    }

    /// The lowest top among the blocks the box overlaps: where to lift it out.
    pub(super) fn lowest_top_inside(&self, solid: &impl Solids) -> Option<f64> {
        let mut lowest: Option<f64> = None;
        self.each_box(solid, |block| {
            if self.meets(&block) {
                let top = block.max.y;
                lowest = Some(lowest.map_or(top, |low| low.min(top)));
            }
            false
        });
        lowest
    }

    /// Whether any block under the box (within `depth`) is solid.
    pub fn supported(&self, depth: f64, solid: &impl Solids) -> bool {
        self.sweep(1, -depth, solid) > -depth
    }
}
