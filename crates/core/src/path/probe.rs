//! What a body would meet at some place: the questions every move is made of.

use super::search::Node;
use super::walker::UNIT;
use super::{Grid, PathBlock, Walker};
use crate::coords::{BlockPos, ColumnHasher};
use crate::physics::Aabb;
use glam::DVec3;
use std::cell::RefCell;
use std::collections::HashMap;
use std::hash::BuildHasherDefault;

/// Contact without overlap.
const EPSILON: f64 = 1e-6;
/// How deep under the water the bottom is looked for, in blocks.
const DEEPEST: i32 = 64;

type Known = HashMap<(Node, i32), Option<Place>, BuildHasherDefault<ColumnHasher>>;

pub(super) struct Probe<'a, G> {
    grid: &'a G,
    pub walker: &'a Walker,
    /// The places already looked at in a search, by where one comes from and how far up:
    /// each has up to 26 neighbours asking.
    known: RefCell<Known>,
}

/// A place one can be, and what the moves to it ask.
#[derive(Debug, Clone, Copy)]
pub(super) struct Place {
    pub node: Node,
    pub rest: Rest,
    /// No block at all where the body is.
    pub bare: bool,
    /// Something that hurts is within a block.
    pub close_call: bool,
}

/// What a box overlaps.
#[derive(Debug, Default)]
pub(super) struct Met {
    /// The lowest top of what stops it, in sixteenths.
    pub top: Option<i32>,
    pub harm: bool,
    pub wet: bool,
    /// Some block, whether it touches it or not.
    pub block: bool,
    /// A door to open to stand there.
    pub door: Option<BlockPos>,
}

impl Met {
    pub fn is_clear(&self) -> bool {
        self.top.is_none() && !self.harm
    }

    pub fn is_bare(&self) -> bool {
        !self.block && !self.harm && self.door.is_none()
    }
}

/// Where a body comes to rest at some place.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub(super) struct Rest {
    /// Its feet, in sixteenths.
    pub y: i32,
    /// Top of the water it stands or floats in.
    pub water: Option<i32>,
    /// Kept up by the water.
    pub afloat: bool,
    /// Something to climb is at hand.
    pub ladder: bool,
}

fn cells(min: f64, max: f64) -> std::ops::RangeInclusive<i32> {
    (min + EPSILON).floor() as i32..=(max - EPSILON).floor() as i32
}

pub(super) fn height(y: i32) -> f64 {
    f64::from(y) / f64::from(UNIT)
}

impl<'a, G: Grid> Probe<'a, G> {
    pub fn new(grid: &'a G, walker: &'a Walker) -> Self {
        Self {
            grid,
            walker,
            known: RefCell::default(),
        }
    }

    /// `look`, once for each `from` and `up`.
    pub fn once(
        &self,
        from: Node,
        up: i32,
        look: impl FnOnce() -> Option<(Node, Rest, Met)>,
    ) -> Option<Place> {
        if let Some(place) = self.known.borrow().get(&(from, up)) {
            return *place;
        }
        let place = look().map(|(node, rest, met)| Place {
            node,
            rest,
            bare: met.is_bare(),
            close_call: self.walker.costs.danger > 0.0 && self.is_close_call(self.feet(node)),
        });
        self.known.borrow_mut().insert((from, up), place);
        place
    }

    pub fn body(&self, feet: DVec3) -> Aabb {
        Aabb::standing(feet, self.walker.width, self.walker.height)
    }

    /// What `block` stops this walker with, and whether it is a door it opens.
    fn barrier(&self, block: &PathBlock) -> (crate::shape::Shape, bool) {
        match block.opened.filter(|_| self.walker.costs.doors.is_some()) {
            Some(opened) => (opened, true),
            None => (block.shape, false),
        }
    }

    pub fn look(&self, space: &Aabb) -> Met {
        let mut met = Met::default();
        let rows = cells(space.min.y, space.max.y);
        let below = *rows.start() - 1;
        for x in cells(space.min.x, space.max.x) {
            for z in cells(space.min.z, space.max.z) {
                for y in below..=*rows.end() {
                    let block = self.grid.block(x, y, z);
                    let (shape, door) = self.barrier(&block);
                    if y > below {
                        met.harm |= block.harm;
                        met.wet |= block.liquid > 0;
                        if door {
                            met.door = Some(BlockPos::new(x, y, z));
                        }
                    } else if !shape.overflows() {
                        continue;
                    }
                    if shape.is_empty() {
                        continue;
                    }
                    met.block = true;
                    let corner = DVec3::new(f64::from(x), f64::from(y), f64::from(z));
                    for cuboid in shape.barrier() {
                        let (min, max) = cuboid.bounds();
                        let (min, max) = (corner + DVec3::from(min), corner + DVec3::from(max));
                        let over = (0..3).all(|axis| {
                            space.min[axis] + EPSILON < max[axis]
                                && min[axis] + EPSILON < space.max[axis]
                        });
                        if over {
                            let top = y * UNIT + i32::from(cuboid.max[1]);
                            met.top = Some(met.top.map_or(top, |lowest| lowest.min(top)));
                        }
                    }
                }
            }
        }
        met
    }

    /// The top of the water whose bottom or middle is at `feet`.
    fn surface(&self, x: i32, feet: i32, z: i32) -> Option<i32> {
        let first = feet.div_euclid(UNIT);
        let mut top = None;
        for y in first..first + DEEPEST {
            let block = self.grid.block(x, y, z);
            if !block.is_water() {
                break;
            }
            top = Some(y * UNIT + i32::from(block.liquid));
        }
        top.filter(|&top| top > feet)
    }

    /// Where a body, free at `feet`, comes down to: at most `down` lower, deeper under
    /// water. `None` over a fall, something that hurts, or water it does not go in.
    pub fn rest(&self, feet: DVec3, from: i32, down: i32, width: f64) -> Option<Rest> {
        let space = Aabb::standing(feet, width, 1.0);
        let (x, z) = (feet.x.floor() as i32, feet.z.floor() as i32);
        let mut water = self.surface(x, from, z);
        let mut row = from.div_euclid(UNIT);
        loop {
            let block = self.grid.block(x, row, z);
            let base = row * UNIT;
            if water.is_none() && block.is_water() {
                water = Some(base + i32::from(block.liquid));
            }
            let ladder = self.walker.climbs_ladders() && block.climb.is_some();
            let footing = self.footing(&space, row, from).ok()?;
            let held = ladder.then_some(if from < base + UNIT { from } else { base });
            if let Some(y) = footing.or(held) {
                let allowed = water.is_some() || ladder || from - y <= down;
                return allowed.then(|| self.settle(y, water, ladder))?;
            }
            let afloat = water.filter(|top| top - base >= self.walker.waterline);
            if self.walker.floats && afloat.is_some() {
                return self.settle(base, water, false);
            }
            // Any fall, where one is taken, may end in water.
            let deepest = if water.is_some() || down > 0 {
                DEEPEST * UNIT
            } else {
                down
            };
            if from - base > deepest {
                return None;
            }
            row -= 1;
        }
    }

    fn settle(&self, y: i32, water: Option<i32>, ladder: bool) -> Option<Rest> {
        let water = water.filter(|&top| top > y);
        let line = self.walker.waterline;
        let deep = water.is_some_and(|top| top - y >= line);
        if deep && !self.walker.deep {
            return None;
        }
        let afloat = deep && self.walker.floats;
        let y = water.filter(|_| afloat).map_or(y, |top| top - line);
        Some(Rest {
            y,
            water,
            afloat,
            ladder,
        })
    }

    /// The highest support in a row of cells, not above `from`; an error over what hurts,
    /// and over a fence: nobody walks on one.
    fn footing(&self, space: &Aabb, row: i32, from: i32) -> Result<Option<i32>, ()> {
        let mut best: Option<i32> = None;
        let mut on_fence = false;
        for x in cells(space.min.x, space.max.x) {
            for z in cells(space.min.z, space.max.z) {
                for y in [row, row - 1] {
                    let block = self.grid.block(x, y, z);
                    let (shape, _) = self.barrier(&block);
                    if y == row && block.harm {
                        return Err(());
                    }
                    if shape.is_empty() || (y < row && !shape.overflows()) {
                        continue;
                    }
                    let corner = (f64::from(x), f64::from(z));
                    for cuboid in shape.barrier() {
                        let (min, max) = cuboid.bounds();
                        let over = space.min.x + EPSILON < corner.0 + max[0]
                            && corner.0 + min[0] + EPSILON < space.max.x
                            && space.min.z + EPSILON < corner.1 + max[2]
                            && corner.1 + min[2] + EPSILON < space.max.z;
                        let top = y * UNIT + i32::from(cuboid.max[1]);
                        if over && top <= from && best.is_none_or(|best| top > best) {
                            best = Some(top);
                            on_fence = shape.overflows();
                        }
                    }
                }
            }
        }
        if on_fence { Err(()) } else { Ok(best) }
    }

    /// Something that hurts is within a block.
    pub fn is_close_call(&self, feet: DVec3) -> bool {
        let space = self.body(feet);
        let near = |min: f64, max: f64| (min - 0.7).floor() as i32..=(max + 0.7).floor() as i32;
        let y = feet.y.floor() as i32;
        let (across, along) = (
            near(space.min.x, space.max.x),
            near(space.min.z, space.max.z),
        );
        // At most two sections each way: its corners are in all of them.
        let harmless = [*across.start(), *across.end()].into_iter().all(|x| {
            [*along.start(), *along.end()].into_iter().all(|z| {
                [y - 1, y + 1]
                    .iter()
                    .all(|&y| self.grid.is_harmless(x, y, z))
            })
        });
        !harmless
            && across.into_iter().any(|x| {
                (along.clone()).any(|z| (y - 1..=y + 1).any(|y| self.grid.block(x, y, z).harm))
            })
    }

    /// In the water, back included.
    pub fn is_under_water(&self, feet: DVec3) -> bool {
        let (x, z) = (feet.x.floor() as i32, feet.z.floor() as i32);
        let feet = (feet.y * f64::from(UNIT)) as i32;
        let back = feet + ((self.walker.height - 0.1) * f64::from(UNIT)) as i32;
        self.surface(x, feet, z).is_some_and(|top| top > back)
    }
}
