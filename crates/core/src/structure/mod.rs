//! Structural integrity: a block given an overhang in its pack may reach that many blocks
//! out from what holds it; beyond, it falls straight down and stays where it lands, like
//! sand. Only blocks around a change are looked at, never the whole world, so terrain as
//! generated (caves, cliffs, trees) stands until someone digs or builds next to it.
//!
//! The distance of a block to its support: 0 when it rests on a column reaching the
//! ground or an anchor (bedrock), the distance of the block it rests on, or one more than
//! a neighbour beside or above it (hanging). Solid blocks without an overhang (chests,
//! leaves, ice) are rigid: they never move, and pass support on like the longest overhang
//! while they are held themselves.

mod region;
#[cfg(test)]
mod tests;

use crate::content::{BlockId, Content, Face, MAX_OVERHANG};
use crate::coords::BlockPos;
use crate::updates::{BlockAccess, Cell, cell};
use region::Survey;
use serde::{Deserialize, Serialize};
use std::collections::BTreeSet;

/// Smallest budget of a tick, whatever the world file says.
const MIN_CELLS_PER_TICK: u32 = 64;
/// Cells looked at by one preview of the reach left.
const PREVIEW_BUDGET: u32 = 1024;

/// World option: blocks may fall, and how much work a tick may spend on it.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct StructureSettings {
    pub enabled: bool,
    /// Blocks looked at per tick at most; a larger structure is looked at over several
    /// ticks.
    pub cells_per_tick: u32,
}

impl Default for StructureSettings {
    fn default() -> Self {
        Self {
            enabled: true,
            cells_per_tick: 8_192,
        }
    }
}

impl StructureSettings {
    /// Worlds made before structural integrity existed keep their buildings standing.
    pub fn older_world() -> Self {
        Self {
            enabled: false,
            ..Self::default()
        }
    }
}

/// How a block takes part in structures.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
enum Kind {
    /// Not solid: holds nothing, a falling block crushes it (its item drops).
    #[default]
    Open,
    /// Not solid but never crushed (contents, portal): a falling block stops above it.
    Firm,
    /// An anchor (bedrock, the bottom of the world, an unloaded column): holds anything.
    Fixed,
    /// Solid without an overhang: never moves, holds while held.
    Rigid,
    /// Solid with an overhang.
    Span(u8),
}

impl Kind {
    /// The reach of a block taking part in structures (rigid ones pass support on like
    /// the longest overhang).
    fn reach(self) -> Option<u8> {
        match self {
            Self::Span(span) => Some(span),
            Self::Rigid => Some(MAX_OVERHANG),
            _ => None,
        }
    }
}

/// The overhang of every block, indexed by `BlockId`.
#[derive(Debug, Clone, Default)]
pub struct StructureRules {
    kinds: Vec<Kind>,
}

impl StructureRules {
    pub fn new(content: &Content) -> Self {
        let kinds = content
            .blocks
            .iter()
            .map(|(_, _, block)| {
                let keeps =
                    block.container.is_some() || block.station.is_some() || block.furnace.is_some();
                match (block.solid, block.anchor, block.overhang) {
                    (false, true, _) => Kind::Firm,
                    (false, false, _) if keeps => Kind::Firm,
                    (false, false, _) => Kind::Open,
                    (true, true, _) => Kind::Fixed,
                    (true, false, None) => Kind::Rigid,
                    (true, false, Some(span)) => Kind::Span(span.min(MAX_OVERHANG)),
                }
            })
            .collect();
        Self { kinds }
    }

    fn kind(&self, block: BlockId) -> Kind {
        self.kinds
            .get(usize::from(block.0))
            .copied()
            .unwrap_or_default()
    }

    /// The overhang of `block`, if it may fall.
    pub fn span(&self, block: BlockId) -> Option<u8> {
        match self.kind(block) {
            Kind::Span(span) => Some(span),
            _ => None,
        }
    }

    /// A falling block crushes `block` (its item drops).
    pub fn is_crushed(&self, block: BlockId) -> bool {
        block != BlockId::AIR && self.kind(block) == Kind::Open
    }

    /// How the cell at `pos` takes part: below the world and unloaded columns hold
    /// anything; the top of the world and its border hold nothing.
    fn kind_at(&self, world: &impl BlockAccess, pos: BlockPos) -> Kind {
        match cell(world, pos) {
            Cell::Unloaded => Kind::Fixed,
            Cell::Wall if pos.y < 0 => Kind::Fixed,
            Cell::Wall => Kind::Firm,
            Cell::Block(block) => self.kind(block),
        }
    }
}

/// How far a block would stand from its support.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Reach {
    pub span: u8,
    /// `None`: nothing holds it close enough.
    pub distance: Option<u8>,
    /// Something solid lies beneath: out of reach, it stays but holds nothing.
    pub resting: bool,
}

impl Reach {
    /// Blocks it could still reach out beyond itself; `None` when out of reach.
    pub fn left(self) -> Option<u8> {
        self.distance
            .filter(|&d| d <= self.span)
            .map(|d| self.span - d)
    }
}

/// The reach `block` would have once put at `pos`; `None` when it never falls.
pub fn reach(
    world: &impl BlockAccess,
    rules: &StructureRules,
    pos: BlockPos,
    block: BlockId,
) -> Option<Reach> {
    let span = rules.span(block)?;
    let placed = Placed { world, pos, block };
    let mut survey = Survey::default();
    let mut budget = PREVIEW_BUDGET;
    survey.begin(&placed, rules, [pos]);
    if !survey.explore(&placed, rules, &mut budget) {
        survey.hold_frontier();
    }
    survey.measure(&placed, rules);
    Some(Reach {
        span,
        distance: survey.distance(pos),
        resting: rules.kind_at(world, below(pos)) != Kind::Open,
    })
}

fn below(pos: BlockPos) -> BlockPos {
    BlockPos::new(pos.x, pos.y - 1, pos.z)
}

/// Blocks changed since the last look, and the look in progress.
#[derive(Default)]
pub struct Integrity {
    settings: StructureSettings,
    changed: BTreeSet<BlockPos>,
    /// The changes the survey in progress started from (empty: none in progress).
    surveying: BTreeSet<BlockPos>,
    /// Kept between looks to reuse its memory.
    survey: Survey,
}

impl Integrity {
    /// Turning it off forgets the changes waiting: nothing falls any more.
    /// The budget of a tick is at least `MIN_CELLS_PER_TICK`, so that every look ends.
    pub fn set_settings(&mut self, settings: StructureSettings) {
        self.settings = StructureSettings {
            cells_per_tick: settings.cells_per_tick.max(MIN_CELLS_PER_TICK),
            ..settings
        };
        if !settings.enabled {
            self.changed.clear();
            self.surveying.clear();
        }
    }

    /// `pos` went from `old` to `new`: kept when it may hold or lose a structure.
    pub fn note(&mut self, rules: &StructureRules, pos: BlockPos, old: BlockId, new: BlockId) {
        if self.settings.enabled && rules.kind(old) != rules.kind(new) {
            self.changed.insert(pos);
        }
    }

    pub fn is_enabled(&self) -> bool {
        self.settings.enabled
    }

    pub fn is_idle(&self) -> bool {
        self.changed.is_empty() && self.surveying.is_empty()
    }

    /// The blocks around the changes that must fall, lowest first. A structure larger
    /// than the budget of a tick is looked at over several ticks, and started again when
    /// a change touches it meanwhile; nothing falls before it is looked at whole.
    pub fn fallers(&mut self, world: &impl BlockAccess, rules: &StructureRules) -> Vec<BlockPos> {
        if self.surveying.is_empty() {
            if self.changed.is_empty() {
                return Vec::new();
            }
            self.surveying = std::mem::take(&mut self.changed);
            self.begin(world, rules);
        } else if self.changed.iter().any(|&pos| self.survey.touches(pos)) {
            self.surveying.append(&mut self.changed);
            self.begin(world, rules);
        }
        let mut budget = self.settings.cells_per_tick;
        if !self.survey.explore(world, rules, &mut budget) {
            return Vec::new();
        }
        self.surveying.clear();
        self.survey.measure(world, rules);
        self.survey.fallers(world, rules)
    }

    fn begin(&mut self, world: &impl BlockAccess, rules: &StructureRules) {
        let starts = self
            .surveying
            .iter()
            .flat_map(|&pos| std::iter::once(pos).chain(Face::ALL.map(|face| pos.neighbour(face))));
        self.survey.begin(world, rules, starts);
    }
}

/// Where a block falling from `pos` comes to rest: the lowest of the open cells below
/// it, `None` when it cannot move. It stops above anything solid, anything never
/// crushed, the bottom of the world and unloaded columns.
pub fn landing(
    world: &impl BlockAccess,
    rules: &StructureRules,
    pos: BlockPos,
) -> Option<BlockPos> {
    let mut at = pos;
    while rules.kind_at(world, below(at)) == Kind::Open {
        at = below(at);
    }
    (at != pos).then_some(at)
}

/// `world` with one block put in, for previews.
struct Placed<'a, W> {
    world: &'a W,
    pos: BlockPos,
    block: BlockId,
}

impl<W: BlockAccess> BlockAccess for Placed<'_, W> {
    fn block(&self, pos: BlockPos) -> Option<BlockId> {
        if pos == self.pos {
            return Some(self.block);
        }
        self.world.block(pos)
    }

    fn set_block(&mut self, _pos: BlockPos, _block: BlockId) -> bool {
        false
    }

    fn contains(&self, pos: BlockPos) -> bool {
        self.world.contains(pos)
    }
}
