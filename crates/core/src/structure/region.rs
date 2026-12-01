//! The structure around some changed blocks: the blocks with a reach joined to them, up
//! to the first ones standing on a column that reaches the ground, then each one's
//! distance to its support (a breadth-first search where resting costs nothing).

use super::{Kind, StructureRules, below};
use crate::content::{Face, MAX_OVERHANG};
use crate::coords::BlockPos;
use crate::updates::BlockAccess;
use std::collections::{HashMap, VecDeque};

/// A column of blocks with a reach taller than this is taken as reaching the ground.
const COLUMN_DEPTH: u32 = 64;
const SIDES: [Face; 4] = [Face::North, Face::South, Face::East, Face::West];

#[derive(Debug, Clone, Copy)]
struct Node {
    reach: u8,
    /// Never moves (no overhang of its own).
    rigid: bool,
    /// Rests on a column reaching the ground, or lies beyond the radius: held.
    held: bool,
    distance: Option<u8>,
    /// The change it was found from.
    origin: BlockPos,
}

#[derive(Default)]
pub(super) struct Survey {
    nodes: HashMap<BlockPos, Node>,
    /// In the order found: keeps the outcome deterministic.
    order: Vec<BlockPos>,
    /// Found, not looked at yet.
    queue: VecDeque<BlockPos>,
    /// Distances still to spread (kept to reuse its memory).
    spread: VecDeque<(BlockPos, u8)>,
    /// Whether each block looked down from stands on a column reaching the ground:
    /// a column is read once per survey.
    columns: HashMap<BlockPos, bool>,
    /// Blocks of the column being read (kept to reuse its memory).
    walked: Vec<BlockPos>,
    /// Blocks farther than this from the change they were found from count as held.
    radius: u16,
}

impl Survey {
    /// Forgets the last survey and starts from `starts` (each with the change it comes
    /// from), looking no farther than `radius` from that change.
    pub(super) fn begin(
        &mut self,
        world: &impl BlockAccess,
        rules: &StructureRules,
        starts: impl IntoIterator<Item = (BlockPos, BlockPos)>,
        radius: u16,
    ) {
        self.nodes.clear();
        self.order.clear();
        self.queue.clear();
        self.columns.clear();
        self.radius = radius;
        for (pos, origin) in starts {
            self.discover(world, rules, pos, origin);
        }
    }

    /// Looks further, spending `budget` (one per block and per block read down a
    /// column); `true` once the whole structure is found.
    pub(super) fn explore(
        &mut self,
        world: &impl BlockAccess,
        rules: &StructureRules,
        budget: &mut u32,
    ) -> bool {
        while *budget > 0 {
            let Some(pos) = self.queue.pop_front() else {
                return true;
            };
            let Some(origin) = self.nodes.get(&pos).map(|node| node.origin) else {
                continue;
            };
            if chebyshev(pos, origin) > u32::from(self.radius) {
                *budget -= 1;
                self.hold(pos);
                continue;
            }
            let (grounded, reads) = self.grounded(world, rules, pos);
            *budget = budget.saturating_sub(1 + reads);
            if grounded {
                self.hold(pos);
                continue;
            }
            for face in Face::ALL {
                self.discover(world, rules, pos.neighbour(face), origin);
            }
        }
        self.queue.is_empty()
    }

    /// The blocks not looked at yet are taken as held (previews only).
    pub(super) fn hold_frontier(&mut self) {
        while let Some(pos) = self.queue.pop_front() {
            self.hold(pos);
        }
    }

    /// Stands on blocks with a reach all the way down to an anchor (or more than
    /// `COLUMN_DEPTH` of them); with the blocks read.
    fn grounded(
        &mut self,
        world: &impl BlockAccess,
        rules: &StructureRules,
        pos: BlockPos,
    ) -> (bool, u32) {
        self.walked.clear();
        let mut at = pos;
        let mut reads = 0;
        let grounded = loop {
            if let Some(&known) = self.columns.get(&at) {
                break known;
            }
            self.walked.push(at);
            if reads == COLUMN_DEPTH {
                break true;
            }
            at = below(at);
            reads += 1;
            match rules.kind_at(world, at) {
                Kind::Open | Kind::Firm => break false,
                Kind::Fixed => break true,
                Kind::Span(_) | Kind::Rigid => {}
            }
        };
        for &cell in &self.walked {
            self.columns.insert(cell, grounded);
        }
        (grounded, reads)
    }

    /// A change at `pos` may alter what this survey found.
    pub(super) fn touches(&self, pos: BlockPos) -> bool {
        self.nodes.contains_key(&pos)
            || Face::ALL
                .iter()
                .any(|&face| self.nodes.contains_key(&pos.neighbour(face)))
    }

    fn discover(
        &mut self,
        world: &impl BlockAccess,
        rules: &StructureRules,
        pos: BlockPos,
        origin: BlockPos,
    ) {
        if self.nodes.contains_key(&pos) {
            return;
        }
        let kind = rules.kind_at(world, pos);
        let Some(reach) = kind.reach() else {
            return;
        };
        let node = Node {
            reach,
            rigid: kind == Kind::Rigid,
            held: false,
            distance: None,
            origin,
        };
        self.nodes.insert(pos, node);
        self.order.push(pos);
        self.queue.push_back(pos);
    }

    fn hold(&mut self, pos: BlockPos) {
        if let Some(node) = self.nodes.get_mut(&pos) {
            node.held = true;
            node.distance = Some(0);
        }
    }

    /// Distances from the held blocks and the anchors, through blocks still within
    /// their own reach.
    pub(super) fn measure(&mut self, world: &impl BlockAccess, rules: &StructureRules) {
        let mut queue = std::mem::take(&mut self.spread);
        queue.clear();
        for &pos in &self.order {
            let Some(node) = self.nodes.get_mut(&pos) else {
                continue;
            };
            if node.held {
                queue.push_front((pos, 0));
            } else if leans_on_anchor(world, rules, pos) {
                node.distance = Some(1);
                queue.push_back((pos, 1));
            }
        }
        while let Some((pos, distance)) = queue.pop_front() {
            let Some(node) = self.nodes.get(&pos).copied() else {
                continue;
            };
            let carries = node.held || distance <= node.reach;
            if node.distance != Some(distance) || !carries {
                continue;
            }
            for face in Face::ALL {
                let step = u8::from(face != Face::Up);
                let next = (pos.neighbour(face), distance + step);
                if !self.offer(next.0, next.1) {
                    continue;
                }
                if step == 0 {
                    queue.push_front(next);
                } else {
                    queue.push_back(next);
                }
            }
        }
        self.spread = queue;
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

    /// The change `pos` was found from.
    pub(super) fn origin(&self, pos: BlockPos) -> Option<BlockPos> {
        self.nodes.get(&pos).map(|node| node.origin)
    }

    pub(super) fn distance(&self, pos: BlockPos) -> Option<u8> {
        self.nodes.get(&pos).and_then(|node| node.distance)
    }

    /// Blocks with an overhang out of reach, with an open cell beneath, lowest first.
    /// Rigid blocks out of reach stay where they are and hold nothing.
    pub(super) fn fallers(
        &self,
        world: &impl BlockAccess,
        rules: &StructureRules,
    ) -> Vec<BlockPos> {
        let out_of_reach =
            |node: &Node| !node.held && !node.rigid && node.distance.is_none_or(|d| d > node.reach);
        let mut fallers: Vec<BlockPos> = (self.order.iter().copied())
            .filter(|pos| self.nodes.get(pos).is_some_and(out_of_reach))
            .filter(|&pos| rules.kind_at(world, below(pos)) == Kind::Open)
            .collect();
        fallers.sort_by_key(|pos| (pos.y, pos.x, pos.z));
        fallers
    }
}

/// An anchor beside or above it.
fn leans_on_anchor(world: &impl BlockAccess, rules: &StructureRules, pos: BlockPos) -> bool {
    SIDES
        .iter()
        .chain(&[Face::Up])
        .any(|&face| rules.kind_at(world, pos.neighbour(face)) == Kind::Fixed)
}

fn chebyshev(a: BlockPos, b: BlockPos) -> u32 {
    let dx = a.x.abs_diff(b.x);
    let dy = a.y.abs_diff(b.y);
    let dz = a.z.abs_diff(b.z);
    dx.max(dy).max(dz)
}
