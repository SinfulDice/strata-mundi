//! The moves of who walks: to the cells around, one step or jump up, a safe drop down,
//! through the water, up ladders and walls.

use super::probe::{Met, Place, Probe, Rest, height};
use super::search::{Move, Node};
use super::walker::UNIT;
use super::{Grid, Step};
use crate::physics::Aabb;
use glam::DVec3;

const SIDES: [(i32, i32); 4] = [(1, 0), (0, 1), (-1, 0), (0, -1)];
/// How far out of the water a bank may be to climb on it.
const BANK: i32 = UNIT / 2;
/// Cost of a block down, added to the way.
const DROP: f64 = 0.1;
const CLIMB: f64 = 1.5;
/// Instead of how far up, for a place where nothing is underfoot.
const HANGING: i32 = -1;
/// Places tried along a staircase between two cells.
const STRIDES: i32 = 8;

pub(super) fn union(a: Aabb, b: Aabb) -> Aabb {
    Aabb {
        min: a.min.min(b.min),
        max: a.max.max(b.max),
    }
}

impl<G: Grid> Probe<'_, G> {
    /// The middle of the cells of `node`, at its height.
    pub fn feet(&self, node: Node) -> DVec3 {
        let half = f64::from(self.walker.cells) / 2.0;
        let (x, z) = (f64::from(node.x), f64::from(node.z));
        DVec3::new(x + half, height(node.y), z + half)
    }

    /// Where it stands on the cells of `from`, coming at its height, sixteenths.
    pub fn stand(&self, from: Node, up: i32) -> Option<Place> {
        self.once(from, up, || self.stands(from, up, self.walker.fall))
    }

    pub fn stands(&self, from: Node, up: i32, down: i32) -> Option<(Node, Rest, Met)> {
        let mut node = from;
        let mut met = loop {
            let met = self.look(&self.body(self.feet(node)));
            if met.harm {
                return None;
            }
            let Some(top) = met.top else {
                break met;
            };
            if top - from.y > up {
                return None;
            }
            node.y = top;
        };
        let rest = self.rest(self.feet(node), node.y, down, self.walker.width)?;
        if rest.y != node.y {
            node.y = rest.y;
            met = self.look(&self.body(self.feet(node)));
        }
        met.is_clear().then_some((node, rest, met))
    }

    /// Every move from `node`.
    pub fn walk(&self, node: Node, moves: &mut Vec<Move>) {
        let here = self
            .rest(self.feet(node), node.y, 0, self.walker.width)
            .filter(|rest| rest.y == node.y);
        let met = self.look(&self.body(self.feet(node)));
        // Nothing underfoot: it holds on to something, or rises through the water.
        let water = (here.and_then(|rest| rest.water)).or(met.wet.then_some(node.y));
        let held = here.is_none_or(|rest| rest.ladder);
        let up = match (here, water) {
            (Some(rest), Some(top)) if rest.afloat => top - node.y + BANK,
            (_, Some(_)) => UNIT,
            // One block may be a staircase.
            _ => UNIT.max(self.walker.jump),
        };
        let start = Start {
            node,
            held,
            wet: water.is_some(),
            bare: met.is_bare(),
        };
        let around = SIDES.map(|(dx, dz)| {
            let to = self.stand(node.aside(dx, dz), up)?;
            let found = self.passage(&start, &to, &[])?;
            moves.push(found);
            Some((to, found.step))
        });
        for index in 0..4 {
            let (a, b) = (SIDES[index], SIDES[(index + 1) % 4]);
            let beside = [around[index], around[(index + 1) % 4]];
            let [
                Some((left, Step::Walk | Step::Swim)),
                Some((right, Step::Walk | Step::Swim)),
            ] = beside
            else {
                continue;
            };
            let step = self.walker.step;
            let Some(to) = self.stand(node.aside(a.0 + b.0, a.1 + b.1), up) else {
                continue;
            };
            let is_level = |place: &Place| (place.node.y - node.y).abs() <= step;
            if [left, right, to].iter().all(is_level) {
                moves.extend(self.passage(&start, &to, &[left, right]));
            }
        }
        self.climb(&start, here, moves);
        if self.walker.climbs_walls() && here.is_some() {
            self.over_the_edge(&start, moves);
        }
    }

    /// Aside, hanging on the same wall.
    fn along_the_wall(&self, from: &Start, moves: &mut Vec<Move>) {
        for (dx, dz) in SIDES {
            let to = from.node.aside(dx, dz);
            let Some(place) = self.once(to, HANGING, || self.hangs(to)) else {
                continue;
            };
            let (here, there) = (self.feet(from.node), self.feet(to));
            if self
                .look(&union(self.body(here), self.body(there)))
                .is_clear()
            {
                moves.push(self.weighed(&place, Step::Climb, CLIMB, None));
            }
        }
    }

    /// Off a ledge, to hang on the side of what it stood on.
    fn over_the_edge(&self, from: &Start, moves: &mut Vec<Move>) {
        let row = (from.node.y - 1).div_euclid(UNIT) * UNIT;
        for (dx, dz) in SIDES {
            let beside = from.node.aside(dx, dz);
            let to = Node { y: row, ..beside };
            let place = self.once(to, HANGING, || self.hangs(to));
            let Some(place) = place else { continue };
            let space = union(
                self.body(self.feet(from.node)),
                self.body(self.feet(beside)),
            );
            if self.look(&space).is_clear() {
                moves.push(self.weighed(&place, Step::Climb, 1.0 + CLIMB, None));
            }
        }
    }

    /// Whether it holds on to a wall there, nothing underfoot.
    fn hangs(&self, node: Node) -> Option<(Node, Rest, Met)> {
        let feet = self.feet(node);
        let met = self.look(&self.body(feet));
        let holds = met.is_clear() && !met.wet && self.wall_beside(feet).is_some();
        holds.then_some((node, Rest::default(), met))
    }

    /// The move between two cells side by side; `beside`: the two places a diagonal goes
    /// between.
    fn passage(&self, from: &Start, place: &Place, beside: &[Place]) -> Option<Move> {
        let (to, rest) = (place.node, place.rest);
        let level = |other: &Place| other.bare && other.node.y == from.node.y;
        let mut door = None;
        if !(from.bare && level(place) && beside.iter().all(level)) {
            let heights = beside.iter().map(|other| other.node.y);
            let highest = heights.fold(from.node.y.max(to.y), i32::max);
            let at = |node: Node| self.body(self.feet(Node { y: highest, ..node }));
            let met = self.look(&union(at(from.node), at(to)));
            if !met.is_clear() {
                return None;
            }
            door = met.door;
        }
        let rise = to.y - from.node.y;
        let walks = rise.abs() <= self.walker.step;
        let step = if rest.afloat || (from.wet && !walks && rise > 0) {
            Step::Swim
        } else if walks || (rise > 0 && rise <= UNIT && self.strides(from.node, to)) {
            Step::Walk
        } else if rise < 0 {
            Step::Drop
        } else if from.held {
            Step::Climb
        } else if rise <= self.walker.jump {
            Step::Jump
        } else {
            return None;
        };
        let costs = &self.walker.costs;
        let across = if beside.is_empty() {
            1.0
        } else {
            std::f64::consts::SQRT_2
        };
        let mut cost = across * rest.water.map_or(1.0, |_| f64::from(costs.water));
        cost += match step {
            Step::Jump => f64::from(costs.jump),
            Step::Drop => DROP * -height(rise),
            _ => 0.0,
        };
        Some(self.weighed(place, step, cost, door))
    }

    /// The move, dearer next to what hurts and through a door.
    pub fn weighed(
        &self,
        to: &Place,
        step: Step,
        mut cost: f64,
        door: Option<crate::coords::BlockPos>,
    ) -> Move {
        let costs = &self.walker.costs;
        if to.close_call {
            cost += f64::from(costs.danger);
        }
        if door.is_some() {
            cost += f64::from(costs.doors.unwrap_or(0.0));
        }
        Move {
            to: to.node,
            step,
            cost,
            door,
        }
    }

    /// Whether it walks up from one cell to the next without jumping (stairs).
    fn strides(&self, from: Node, to: Node) -> bool {
        let (a, b) = (self.feet(from), self.feet(to));
        let mut y = from.y;
        for stride in 1..=STRIDES {
            let along = a.lerp(b, f64::from(stride) / f64::from(STRIDES));
            while let Some(top) = self.look(&self.body(along.with_y(height(y)))).top {
                if top - y > self.walker.step {
                    return false;
                }
                y = top;
            }
        }
        y == to.y
    }

    /// Straight up or down a ladder, up a wall, up through the water.
    fn climb(&self, from: &Start, here: Option<Rest>, moves: &mut Vec<Move>) {
        let node = from.node;
        let feet = self.feet(node);
        let ladder = here.is_some_and(|rest| rest.ladder);
        let wall = self.walker.climbs_walls() && self.wall_beside(feet).is_some();
        let above = (node.y.div_euclid(UNIT) + 1) * UNIT;
        let rises = from.wet && !self.walker.floats && self.walker.deep;
        if ladder || wall || rises {
            let to = Node { y: above, ..node };
            // Up to the surface, no higher.
            let reached = self.look(&self.body(self.feet(to)));
            let space = union(self.body(feet), self.body(self.feet(to)));
            if (ladder || wall || reached.wet) && self.look(&space).is_clear() {
                let step = if ladder || wall {
                    Step::Climb
                } else {
                    Step::Swim
                };
                let hung = || Some((to, Rest::default(), reached));
                let place = self.once(to, HANGING, hung);
                moves.extend(place.map(|place| self.weighed(&place, step, CLIMB, None)));
            }
        }
        if ladder || here.is_none() {
            let below = Node {
                y: node.y - 1,
                ..node
            };
            // From a wall, it may let go.
            let down = match self.walker.climbs_walls() {
                true => self.walker.fall.max(UNIT - 1),
                false => UNIT - 1,
            };
            let place = self.once(below, 0, || self.stands(below, 0, down));
            if let Some(place) = place.filter(|place| place.node.y < node.y) {
                let fallen = node.y - place.node.y;
                let step = match fallen > UNIT {
                    true => Step::Drop,
                    false => Step::Climb,
                };
                moves.push(self.weighed(&place, step, height(fallen).max(1.0), None));
            }
            if self.walker.climbs_walls() && here.is_none() {
                let row = (node.y - 1).div_euclid(UNIT) * UNIT;
                let below = Node { y: row, ..node };
                let place = self.once(below, HANGING, || self.hangs(below));
                moves.extend(place.map(|place| self.weighed(&place, Step::Climb, 1.0, None)));
                self.along_the_wall(from, moves);
            }
        }
    }

    /// The side of a wall right beside a body, to push against.
    pub fn wall_beside(&self, feet: DVec3) -> Option<(i32, i32)> {
        SIDES.into_iter().find(|&(dx, dz)| {
            let slack = f64::from(self.walker.cells) - self.walker.width + 0.1;
            let push = DVec3::new(f64::from(dx), 0.0, f64::from(dz)) * slack;
            let mut space = self.body(feet + push);
            // The feet must hold: a wall only at the head is no help.
            space.max.y = space.min.y + 0.5;
            self.look(&space).top.is_some()
        })
    }
}

/// Where a move starts.
struct Start {
    node: Node,
    held: bool,
    wet: bool,
    bare: bool,
}
