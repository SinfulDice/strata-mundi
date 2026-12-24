//! The moves of who swims or flies: in every direction, never cutting a corner.

use super::ground::union;
use super::probe::{Met, Place, Probe, Rest};
use super::search::{Move, Node};
use super::walker::UNIT;
use super::{Grid, Step};
use crate::content::Movement;
use glam::DVec3;

impl<G: Grid> Probe<'_, G> {
    /// Room under it when it is in the middle of the cells it takes, sixteenths.
    fn slack(&self) -> i32 {
        let height = self.walker.height;
        ((height.ceil() - height) / 2.0 * f64::from(UNIT)) as i32
    }

    fn is_flyer(&self) -> bool {
        self.walker.movement == Movement::Air
    }

    /// Whether it can be there: in the air, or in the water, and nothing in the way.
    pub fn hovers(&self, feet: DVec3) -> bool {
        self.floats(feet).is_some()
    }

    fn floats(&self, feet: DVec3) -> Option<Met> {
        let met = self.look(&self.body(feet));
        let medium = match self.is_flyer() {
            true => !met.wet,
            false => met.wet && self.is_under_water(feet),
        };
        (met.is_clear() && medium).then_some(met)
    }

    /// The node for a body at `y` over the cells at (x, z), if it fits there.
    pub fn hover(&self, x: i32, y: i32, z: i32) -> Option<Node> {
        let y = y * UNIT + self.slack();
        let node = Node { x, y, z };
        self.hovers(self.feet(node)).then_some(node)
    }

    pub fn drift(&self, node: Node, moves: &mut Vec<Move>) {
        let here = self.feet(node);
        let around: [Option<Place>; 27] = std::array::from_fn(|index| {
            let [dx, dy, dz] = way(index);
            let mut to = node.aside(dx, dz);
            to.y += dy * UNIT;
            let look = || Some((to, Rest::default(), self.floats(self.feet(to))?));
            self.once(to, 0, look)
        });
        let step = if self.is_flyer() {
            Step::Fly
        } else {
            Step::Swim
        };
        for index in (0..27).filter(|&index| index != HERE) {
            let Some(to) = around[index] else {
                continue;
            };
            // Every place touched on the way, from here to there.
            let between = |other: &usize| {
                let (all, part) = (way(index), way(*other));
                (0..3).all(|axis| part[axis] == 0 || part[axis] == all[axis])
            };
            let mut door = None;
            let bare = |other: usize| around[other].is_some_and(|place| place.bare);
            if !(0..27).filter(between).all(bare) {
                let there = self.feet(to.node);
                let met = self.look(&union(self.body(here), self.body(there)));
                if !met.is_clear() || (self.is_flyer() && met.wet) {
                    continue;
                }
                door = met.door;
            }
            let length = f64::from(way(index).iter().map(|step| step * step).sum::<i32>()).sqrt();
            moves.push(self.weighed(&to, step, length, door));
        }
    }
}

/// The middle of the 27 places around and including one.
const HERE: usize = 13;

fn way(index: usize) -> [i32; 3] {
    let index = index as i32;
    [index % 3 - 1, index / 3 % 3 - 1, index / 9 - 1]
}
