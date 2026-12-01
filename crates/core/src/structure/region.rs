//! The structure around some changed blocks: the blocks with an overhang joined to them,
//! up to the first ones standing on a column that reaches the ground, then each one's
//! distance to its support (a breadth-first search where resting costs nothing).

use super::{Kind, StructureRules};
use crate::content::{Face, MAX_OVERHANG};
use crate::coords::BlockPos;
use crate::updates::{BlockAccess, cell};
use std::collections::{HashMap, VecDeque};

/// A column of blocks with an overhang taller than this is taken as reaching the ground.
const COLUMN_DEPTH: i32 = 64;
const SIDES: [Face; 4] = [Face::North, Face::South, Face::East, Face::West];

#[derive(Debug, Clone, Copy)]
struct Node {
    span: u8,
    /// Rests on a column reaching the ground, or lies beyond the work allowed: held.
    held: bool,
    distance: Option<u8>,
}

pub(super) struct Survey {
    nodes: HashMap<BlockPos, Node>,
    /// In the order found: keeps the outcome deterministic.
    order: Vec<BlockPos>,
}

impl Survey {
    /// Gathers the structure joined to `starts`, looking at `budget` blocks at most.
    pub(super) fn new(
        world: &impl BlockAccess,
        rules: &StructureRules,
        starts: impl IntoIterator<Item = BlockPos>,
        budget: &mut u32,
    ) -> Self {
        let mut survey = Self {
            nodes: HashMap::new(),
            order: Vec::new(),
        };
        let mut queue = VecDeque::new();
        for pos in starts {
            survey.discover(world, rules, pos, &mut queue);
        }
        while let Some(pos) = queue.pop_front() {
            if *budget == 0 {
                survey.hold(pos);
                continue;
            }
            *budget -= 1;
            if grounded(world, rules, pos) {
                survey.hold(pos);
                continue;
            }
            for face in Face::ALL {
                survey.discover(world, rules, pos.neighbour(face), &mut queue);
            }
        }
        survey.measure(world, rules);
        survey
    }

    fn discover(
        &mut self,
        world: &impl BlockAccess,
        rules: &StructureRules,
        pos: BlockPos,
        queue: &mut VecDeque<BlockPos>,
    ) {
        if self.nodes.contains_key(&pos) {
            return;
        }
        let Some(span) = rules.cell_span(cell(world, pos)) else {
            return;
        };
        let node = Node {
            span,
            held: false,
            distance: None,
        };
        self.nodes.insert(pos, node);
        self.order.push(pos);
        queue.push_back(pos);
    }

    fn hold(&mut self, pos: BlockPos) {
        if let Some(node) = self.nodes.get_mut(&pos) {
            node.held = true;
            node.distance = Some(0);
        }
    }

    /// Distances from the held blocks and the fixed ones, through blocks still within
    /// their own reach.
    fn measure(&mut self, world: &impl BlockAccess, rules: &StructureRules) {
        let mut queue = VecDeque::new();
        for &pos in &self.order {
            let Some(node) = self.nodes.get_mut(&pos) else {
                continue;
            };
            if node.held {
                queue.push_front((pos, 0));
            } else if leans_on_fixed(world, rules, pos) {
                node.distance = Some(1);
                queue.push_back((pos, 1));
            }
        }
        while let Some((pos, distance)) = queue.pop_front() {
            let Some(node) = self.nodes.get(&pos).copied() else {
                continue;
            };
            let carries = node.held || distance <= node.span;
            if node.distance != Some(distance) || !carries {
                continue;
            }
            for face in Face::ALL {
                let step = u8::from(face != Face::Up);
                if self.offer(pos.neighbour(face), distance + step) {
                    let next = (pos.neighbour(face), distance + step);
                    if step == 0 {
                        queue.push_front(next);
                    } else {
                        queue.push_back(next);
                    }
                }
            }
        }
    }

    /// Whether `distance` is a better one for `pos`, now kept.
    fn offer(&mut self, pos: BlockPos, distance: u8) -> bool {
        let Some(node) = self.nodes.get_mut(&pos) else {
            return false;
        };
        let better = node.distance.is_none_or(|d| distance < d);
        if node.held || !better || distance > MAX_OVERHANG + 1 {
            return false;
        }
        node.distance = Some(distance);
        true
    }

    pub(super) fn distance(&self, pos: BlockPos) -> Option<u8> {
        self.nodes.get(&pos).and_then(|node| node.distance)
    }

    /// Blocks out of reach with nothing solid beneath them, lowest first.
    pub(super) fn fallers(
        &self,
        world: &impl BlockAccess,
        rules: &StructureRules,
    ) -> Vec<BlockPos> {
        let mut fallers: Vec<BlockPos> = self
            .order
            .iter()
            .copied()
            .filter(|pos| {
                self.nodes
                    .get(pos)
                    .is_some_and(|node| !node.held && node.distance.is_none_or(|d| d > node.span))
            })
            .filter(|&pos| {
                let below = cell(world, BlockPos::new(pos.x, pos.y - 1, pos.z));
                rules.cell_kind(below) == Kind::Loose
            })
            .collect();
        fallers.sort_by_key(|pos| (pos.y, pos.x, pos.z));
        fallers
    }
}

/// Stands on blocks with an overhang all the way down to the ground or a fixed block.
fn grounded(world: &impl BlockAccess, rules: &StructureRules, pos: BlockPos) -> bool {
    for depth in 1..=COLUMN_DEPTH {
        let below = BlockPos::new(pos.x, pos.y - depth, pos.z);
        match rules.cell_kind(cell(world, below)) {
            Kind::Loose => return false,
            Kind::Fixed => return true,
            Kind::Span(_) => {}
        }
    }
    true
}

/// A fixed block (or the world's edge, or an unloaded column) beside or above it.
fn leans_on_fixed(world: &impl BlockAccess, rules: &StructureRules, pos: BlockPos) -> bool {
    SIDES
        .iter()
        .chain(&[Face::Up])
        .any(|&face| rules.cell_kind(cell(world, pos.neighbour(face))) == Kind::Fixed)
}
