//! Structural integrity: a block given an overhang in its pack may reach that many blocks
//! out from what holds it; beyond, it falls straight down and stays where it lands, like
//! sand. Only blocks around a change are looked at, never the whole world, so terrain as
//! generated (caves, cliffs, trees) stands until someone digs or builds next to it.
//!
//! The distance of a block to its support: 0 when it rests on a column reaching the
//! ground or a fixed block (no overhang in its pack), the distance of the block it rests
//! on, or one more than a neighbour beside or above it (hanging).

mod region;
#[cfg(test)]
mod tests;

use crate::content::{BlockId, Content, MAX_OVERHANG};
use crate::coords::BlockPos;
use crate::updates::{BlockAccess, Cell, cell};
use region::Survey;
use serde::{Deserialize, Serialize};
use std::collections::BTreeSet;

/// Cells looked at by one preview of the reach left.
const PREVIEW_BUDGET: u32 = 4096;

/// World option: blocks may fall, and how much work a tick may spend on it.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct StructureSettings {
    pub enabled: bool,
    /// Blocks looked at per tick at most; what lies beyond is taken as held.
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
    /// Not solid: holds nothing, and a falling block goes through it.
    #[default]
    Loose,
    /// Solid without an overhang: never falls, holds what leans on it.
    Fixed,
    /// Solid with an overhang.
    Span(u8),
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
            .map(|(_, _, block)| match (block.solid, block.overhang) {
                (false, _) => Kind::Loose,
                (true, None) => Kind::Fixed,
                (true, Some(span)) => Kind::Span(span.min(MAX_OVERHANG)),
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

    fn cell_kind(&self, cell: Cell) -> Kind {
        match cell {
            Cell::Unloaded | Cell::Wall => Kind::Fixed,
            Cell::Block(block) => self.kind(block),
        }
    }

    fn cell_span(&self, cell: Cell) -> Option<u8> {
        match self.cell_kind(cell) {
            Kind::Span(span) => Some(span),
            _ => None,
        }
    }
}

/// How far a block would stand from its support.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Reach {
    pub span: u8,
    /// `None`: nothing holds it close enough, it would fall.
    pub distance: Option<u8>,
}

impl Reach {
    /// Blocks it could still reach out beyond itself; `None` when it would fall.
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
    let mut budget = PREVIEW_BUDGET;
    let survey = Survey::new(&placed, rules, [pos], &mut budget);
    Some(Reach {
        span,
        distance: survey.distance(pos),
    })
}

/// Blocks changed since the last tick, whose surroundings are looked at again.
#[derive(Debug, Default)]
pub struct Integrity {
    settings: StructureSettings,
    changed: BTreeSet<BlockPos>,
}

impl Integrity {
    pub fn new(settings: StructureSettings) -> Self {
        Self {
            settings,
            changed: BTreeSet::new(),
        }
    }

    pub fn settings(&self) -> StructureSettings {
        self.settings
    }

    /// Turning it off forgets the changes waiting: nothing falls any more.
    pub fn set_settings(&mut self, settings: StructureSettings) {
        self.settings = settings;
        if !settings.enabled {
            self.changed.clear();
        }
    }

    /// `pos` went from `old` to `new`: kept when it may hold or lose a structure.
    pub fn note(&mut self, rules: &StructureRules, pos: BlockPos, old: BlockId, new: BlockId) {
        if self.settings.enabled && rules.kind(old) != rules.kind(new) {
            self.changed.insert(pos);
        }
    }

    pub fn is_idle(&self) -> bool {
        self.changed.is_empty()
    }

    /// The blocks around the changes that must fall, lowest first; the changes are
    /// forgotten.
    pub fn fallers(&mut self, world: &impl BlockAccess, rules: &StructureRules) -> Vec<BlockPos> {
        let changed = std::mem::take(&mut self.changed);
        if changed.is_empty() {
            return Vec::new();
        }
        let starts = changed.iter().flat_map(|&pos| {
            std::iter::once(pos).chain(crate::content::Face::ALL.map(|face| pos.neighbour(face)))
        });
        let mut budget = self.settings.cells_per_tick;
        Survey::new(world, rules, starts, &mut budget).fallers(world, rules)
    }
}

/// Where a block falling from `pos` comes to rest: the lowest of the open cells below
/// it, `None` when it cannot move (resting, or above an unloaded column).
pub fn landing(
    world: &impl BlockAccess,
    rules: &StructureRules,
    pos: BlockPos,
) -> Option<BlockPos> {
    let mut at = pos;
    loop {
        let below = BlockPos::new(at.x, at.y - 1, at.z);
        match cell(world, below) {
            Cell::Block(block) if rules.kind(block) == Kind::Loose => at = below,
            Cell::Unloaded => return None,
            _ => return (at != pos).then_some(at),
        }
    }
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
