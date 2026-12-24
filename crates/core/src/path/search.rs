//! A*: the cheapest way first, and the nearest place reached when there is none.

use super::probe::Probe;
use super::route::{End, Route, Step};
use super::walker::UNIT;
use super::{Goal, Grid, Walker};
use crate::coords::{BlockPos, ColumnHasher};
use glam::DVec3;
use std::cmp::Reverse;
use std::collections::{BinaryHeap, HashMap};
use std::hash::{BuildHasherDefault, Hash, Hasher};

/// Places looked at between two questions to `cancelled`.
const PATIENCE: usize = 64;
/// Costs are compared as whole numbers of these parts of a block.
const PRECISION: f64 = 1024.0;

/// A little more than what is left: among ways as good, one is followed to its end.
const EAGER: f64 = 1.01;

/// How much a search may do.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Limits {
    /// Places looked at.
    pub places: usize,
    /// Blocks away from the start.
    pub distance: f64,
}

/// A place: its first cells and the height of the feet, in sixteenths.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) struct Node {
    pub x: i32,
    pub y: i32,
    pub z: i32,
}

impl Node {
    pub fn aside(self, dx: i32, dz: i32) -> Self {
        Self {
            x: self.x + dx,
            z: self.z + dz,
            ..self
        }
    }
}

impl Hash for Node {
    fn hash<H: Hasher>(&self, state: &mut H) {
        state.write_i32(self.x);
        state.write_i32(self.y);
        state.write_i32(self.z);
    }
}

#[derive(Debug, Clone, Copy)]
pub(super) struct Move {
    pub to: Node,
    pub step: Step,
    pub cost: f64,
    pub door: Option<BlockPos>,
}

/// A place reached, and how.
struct Seen {
    node: Node,
    came: Option<(usize, Step, Option<BlockPos>)>,
    cost: f64,
    done: bool,
}

/// The way from `feet` to `goal` for `walker`; `None` when it stands nowhere it can walk
/// from, or once `cancelled`.
pub fn find(
    grid: &impl Grid,
    walker: &Walker,
    feet: DVec3,
    goal: &Goal,
    limits: &Limits,
    cancelled: impl Fn() -> bool,
) -> Option<Route> {
    let probe = Probe::new(grid, walker);
    let start = start(&probe, feet)?;
    let free = walker.is_free();
    let mut seen = vec![Seen {
        node: start,
        came: None,
        cost: 0.0,
        done: false,
    }];
    let mut places: HashMap<Node, usize, BuildHasherDefault<ColumnHasher>> = HashMap::default();
    places.insert(start, 0);
    let mut open = BinaryHeap::from([(Reverse(0_u64), 0_u64, 0_usize)]);
    let mut nearest = (goal.shortfall(probe.feet(start)), 0);
    let (mut end, mut looked) = (End::Nearest, 0);
    let mut moves = Vec::with_capacity(32);
    while let Some((_, _, index)) = open.pop() {
        if std::mem::replace(&mut seen[index].done, true) {
            continue;
        }
        let (node, spent) = (seen[index].node, seen[index].cost);
        let here = probe.feet(node);
        let shortfall = goal.shortfall(here);
        if shortfall < nearest.0 - 1e-9 {
            nearest = (shortfall, index);
        }
        if goal.is_met(here, free) {
            (end, nearest) = (End::Reached, (shortfall, index));
            break;
        }
        if looked >= limits.places {
            end = End::Cut;
            break;
        }
        looked += 1;
        if looked % PATIENCE == 0 && cancelled() {
            return None;
        }
        moves.clear();
        if free {
            probe.drift(node, &mut moves);
        } else {
            probe.walk(node, &mut moves);
        }
        for found in &moves {
            let there = probe.feet(found.to);
            if there.distance(feet) > limits.distance {
                end = End::Cut;
                continue;
            }
            let cost = spent + found.cost + goal.detour(here, there);
            let place = *places.entry(found.to).or_insert_with(|| {
                seen.push(Seen {
                    node: found.to,
                    came: None,
                    cost: f64::INFINITY,
                    done: false,
                });
                seen.len() - 1
            });
            let known = &mut seen[place];
            if known.done || cost >= known.cost {
                continue;
            }
            known.cost = cost;
            known.came = Some((index, found.step, found.door));
            let total = ((cost + goal.estimate(there, free) * EAGER) * PRECISION) as u64;
            // Among equals, the farthest along; then always the same one.
            let along = (cost * PRECISION) as u64;
            open.push((Reverse(total), along, place));
        }
    }
    let mut back = Some(nearest.1);
    let mut way = Vec::new();
    while let Some(index) = back {
        let place = &seen[index];
        way.push((place.node, place.came.map(|(_, step, door)| (step, door))));
        back = place.came.map(|(from, _, _)| from);
    }
    way.reverse();
    Some(Route::straightened(&probe, feet, &way, end, looked))
}

/// The place a body at `feet` stands on or near.
fn start(probe: &Probe<'_, impl Grid>, feet: DVec3) -> Option<Node> {
    let walker = probe.walker;
    let half = f64::from(walker.cells) / 2.0;
    let (x, z) = (
        (feet.x - half).round() as i32,
        (feet.z - half).round() as i32,
    );
    let mut around: Vec<(i32, i32)> = (-1..=1)
        .flat_map(|dx| (-1..=1).map(move |dz| (x + dx, z + dz)))
        .collect();
    let away = |&(x, z): &(i32, i32)| {
        let middle = DVec3::new(f64::from(x) + half, feet.y, f64::from(z) + half);
        middle.distance_squared(feet)
    };
    around.sort_by(|a, b| away(a).total_cmp(&away(b)));
    // A hair higher: feet are never quite where they should be.
    let y = (feet.y * f64::from(UNIT) + 0.1).floor() as i32;
    around.into_iter().find_map(|(x, z)| {
        if walker.is_free() {
            let row = y.div_euclid(UNIT);
            return [row, row + 1, row - 1]
                .into_iter()
                .find_map(|row| probe.hover(x, row, z));
        }
        let fall = walker.fall.max(UNIT * 4);
        let found = probe.stands(Node { x, y, z }, walker.jump.max(UNIT), fall)?;
        Some(found.0)
    })
}
