//! The way found, straightened: as few points as possible, each reached in a straight line.

use super::ground::union;
use super::probe::Probe;
use super::search::Node;
use super::walker::UNIT;
use super::{Goal, Grid, Walker};
use crate::coords::BlockPos;
use glam::DVec3;

/// Places kept between two points of a straight line, at most.
const FARTHEST: usize = 24;
/// Between two looks along a line, and the room wanted aside where there is some.
const STRIDE: f64 = 0.25;
const ROOM: f64 = 0.05;
/// Two cells side by side are closer than this, seen from above, wherever the body is on
/// the first.
const BESIDE: f64 = 1.75;
/// Part of the width that must be over the ground along a line off the grid.
const FOOTING: f64 = 0.5;

/// How the next point is reached.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Step {
    /// Stairs and half blocks included.
    Walk,
    /// Up more than it walks up.
    Jump,
    /// Down more than it walks down.
    Drop,
    /// Up or down a ladder or a wall.
    Climb,
    /// Floating, under water, or out of it.
    Swim,
    Fly,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Waypoint {
    /// Where the feet go.
    pub at: DVec3,
    pub step: Step,
    /// The door to open on the way here.
    pub door: Option<BlockPos>,
}

/// Where a route ends.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum End {
    /// The goal is met there.
    Reached,
    /// The goal cannot be reached: this is as near as it gets.
    Nearest,
    /// The search stopped there: another one from the end may get farther.
    Cut,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Route {
    /// Never the place it starts from.
    pub points: Vec<Waypoint>,
    pub end: End,
    /// Places looked at.
    pub searched: usize,
}

type Cell = (Node, Option<(Step, Option<BlockPos>)>);

impl Route {
    /// `way` from the body at `feet`, whose first place is where it starts.
    pub(super) fn straightened(
        probe: &Probe<'_, impl Grid>,
        feet: DVec3,
        way: &[Cell],
        end: End,
        searched: usize,
    ) -> Self {
        let mut points: Vec<Waypoint> = Vec::new();
        let place = |index: usize| {
            let (node, came) = way[index];
            let (step, door) = came.unwrap_or((Step::Walk, None));
            Waypoint {
                at: probe.feet(node),
                step,
                door,
            }
        };
        let mut from = feet;
        // The first place itself is only worth going to when the next ones are not in line.
        let mut next = 0;
        while next < way.len() {
            let last = way.len().min(next + FARTHEST);
            let reach = (next + 1..last)
                .take_while(|&index| {
                    let to = place(index);
                    let level = matches!(to.step, Step::Walk | Step::Swim | Step::Fly);
                    level && to.door.is_none() && probe.in_line(from, to.at, to.step, true)
                })
                .last();
            let index = reach.unwrap_or(next);
            let point = place(index);
            let here = index == 0 && from.distance(point.at) < STRIDE;
            if !here || way.len() == 1 && end == End::Reached {
                points.push(point);
            }
            from = point.at;
            next = index + 1;
        }
        Self {
            points,
            end,
            searched,
        }
    }

    /// Whether the way from `feet` through the points from `next` on is still as it was
    /// found; `ahead` points are looked at.
    pub fn holds(
        &self,
        grid: &impl Grid,
        walker: &Walker,
        feet: DVec3,
        next: usize,
        ahead: usize,
    ) -> bool {
        let probe = Probe::new(grid, walker);
        let mut from = feet;
        self.points
            .iter()
            .skip(next)
            .take(ahead)
            .all(|to| probe.leads(std::mem::replace(&mut from, to.at), to))
    }

    /// Whether another body, at `feet`, may take this way at its first point: straight there
    /// on the same level, then along points that still hold.
    pub fn welcomes(&self, grid: &impl Grid, walker: &Walker, feet: DVec3) -> bool {
        let probe = Probe::new(grid, walker);
        self.points.first().is_none_or(|first| {
            matches!(first.step, Step::Walk | Step::Swim | Step::Fly)
                && first.door.is_none()
                && probe.in_line(feet, first.at, first.step, true)
                && self.holds(grid, walker, first.at, 1, usize::MAX)
        })
    }

    pub fn last(&self) -> Option<DVec3> {
        self.points.last().map(|point| point.at)
    }

    /// Whether another search from its end may get closer to `goal`.
    pub fn goes_on(&self, goal: &Goal, feet: DVec3) -> bool {
        let gains = |end: DVec3| goal.shortfall(end) < goal.shortfall(feet) - 1.0;
        self.end == End::Cut && self.last().is_some_and(gains)
    }
}

impl<G: Grid> Probe<'_, G> {
    /// Whether a body goes straight from one place to another at the same height without
    /// meeting anything; `careful`: nor passing near what hurts, nor along an edge.
    fn in_line(&self, from: DVec3, to: DVec3, step: Step, careful: bool) -> bool {
        let level = !self.walker.is_free();
        let slack = if step == Step::Swim { 0.3 } else { 1e-3 };
        if level && (from.y - to.y).abs() > slack {
            return false;
        }
        let from = if level { from.with_y(to.y) } else { from };
        let room = f64::from(self.walker.cells) - self.walker.width;
        let wider = if careful && room >= 2.0 * ROOM {
            ROOM
        } else {
            0.0
        };
        let count = (from.distance(to) / STRIDE).ceil().max(1.0) as u32;
        let wet = |feet: DVec3| self.look(&self.body(feet)).wet;
        let dry = level && !wet(from) && !wet(to);
        (1..=count).all(|index| {
            let feet = from.lerp(to, f64::from(index) / f64::from(count));
            if careful && self.walker.costs.danger > 0.0 && self.is_close_call(feet) {
                return false;
            }
            if !level {
                return self.hovers(feet);
            }
            let mut space = self.body(feet);
            (space.min.x, space.max.x) = (space.min.x - wider, space.max.x + wider);
            (space.min.z, space.max.z) = (space.min.z - wider, space.max.z + wider);
            let met = self.look(&space);
            met.is_clear()
                && (!careful || met.door.is_none())
                && !(dry && met.wet)
                && self.is_carried(feet, careful)
        })
    }

    /// Ground, or water it floats on, right at its feet.
    fn is_carried(&self, feet: DVec3, careful: bool) -> bool {
        let y = (feet.y * f64::from(UNIT)).round() as i32;
        let part = if careful { FOOTING } else { 1.0 };
        let rest = self.rest(feet, y, 0, self.walker.width * part);
        rest.is_some_and(|rest| rest.y == y)
    }

    /// Whether `to` is still reached from `from` the way it was meant.
    fn leads(&self, from: DVec3, to: &Waypoint) -> bool {
        if self.walker.is_free() || (from.y - to.at.y).abs() < 1e-3 && to.step == Step::Walk {
            return self.in_line(from, to.at, to.step, false);
        }
        // Between two cells side by side: room at the higher one, and the same footing.
        let highest = from.y.max(to.at.y);
        let space = union(
            self.body(from.with_y(highest)),
            self.body(to.at.with_y(highest)),
        );
        // Up a wall or through deep water, nothing is underfoot.
        let hangs = to.step == Step::Climb || to.step == Step::Swim && !self.walker.floats;
        let carried = hangs || self.is_carried(to.at, false);
        if from.with_y(to.at.y).distance(to.at) < BESIDE {
            return carried && self.look(&space).is_clear();
        }
        to.step == Step::Swim && self.in_line(from, to.at, to.step, false)
    }
}
