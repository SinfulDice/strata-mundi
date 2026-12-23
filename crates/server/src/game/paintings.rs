//! Paintings: using one hangs the next picture that fits the wall, whatever its size.
//! All its cells live and go together, and give one painting back.

use super::Game;
use crate::loader::{Bounded, ColumnLoader};
use strata_core::content::{BlockId, Face, Form, PaintingPart};
use strata_core::coords::BlockPos;
use strata_core::updates::BlockChange;

impl Game {
    /// Right click on a painting: the next picture grows up and right from its bottom left
    /// corner. Like a sign, it changes only for who may break it.
    pub(super) fn change_painting(
        &mut self,
        loader: &mut ColumnLoader,
        pos: BlockPos,
        form: Form,
    ) -> Vec<BlockChange> {
        let mut changes = Vec::new();
        let Some(part) = form.painting() else {
            return changes;
        };
        let old: Vec<BlockPos> = part.cells(pos).map(|(at, _)| at).collect();
        let allowed = loader.block(pos).is_some_and(|block| self.may_break(block));
        let next = self.next_painting(loader, form, part, &old);
        let Some(new) = next.filter(|_| allowed && self.take_action()) else {
            return changes;
        };
        let gone = (old.into_iter())
            .filter(|at| new.iter().all(|(kept, _)| kept != at))
            .map(|at| (at, BlockId::AIR));
        let blocks: Vec<_> = gone.chain(new.iter().copied()).collect();
        self.set_blocks(loader, &blocks, &mut changes);
        changes
    }

    /// The cells of the first picture after `form` with room on the wall.
    fn next_painting(
        &self,
        loader: &ColumnLoader,
        form: Form,
        part: PaintingPart,
        old: &[BlockPos],
    ) -> Option<Vec<(BlockPos, BlockId)>> {
        let list = &self.rules.paintings;
        let current = list.iter().position(|other| other.first == form.first)?;
        let &corner = old.first()?;
        (1..list.len()).find_map(|step| {
            let next = list[(current + step) % list.len()];
            let cells = hung(next, part.wall)?.cells(corner);
            cells
                .map(|(at, cell)| {
                    let free = old.contains(&at)
                        || (loader.block(at))
                            .is_some_and(|b| b == BlockId::AIR || self.rules.is_replaceable(b));
                    let fits = free && at.is_valid(self.border) && self.held(loader, at, cell.wall);
                    fits.then(|| (at, next.with(cell.code())))
                })
                .collect()
        })
    }

    /// Whether the wall on the side `wall` of `pos` holds a painting; so does one not
    /// loaded.
    fn held(&self, loader: &ColumnLoader, pos: BlockPos, wall: Face) -> bool {
        (loader.block(pos.neighbour(wall)))
            .is_none_or(|block| self.rules.updates().holds(block, wall.opposite()))
    }

    /// A painting that lost a cell or its wall goes whole. Whoever took the cell got the
    /// painting; a wall gone gives it back once.
    pub(super) fn settle_paintings(
        &mut self,
        loader: &mut ColumnLoader,
        from: usize,
        changes: &mut Vec<BlockChange>,
    ) {
        let near: Vec<BlockPos> = (changes[from..].iter())
            .flat_map(|&(pos, _)| {
                Face::ALL
                    .map(|side| pos.neighbour(side))
                    .into_iter()
                    .chain([pos])
            })
            .collect();
        for pos in near {
            let Some(form) = loader.block(pos).and_then(|block| self.rules.form(block)) else {
                continue;
            };
            let Some(part) = form.painting() else {
                continue;
            };
            let is_there = |&(at, cell): &(BlockPos, PaintingPart)| {
                (loader.block(at)).is_none_or(|block| block == form.with(cell.code()))
            };
            let (left, lost): (Vec<_>, Vec<_>) = part.cells(pos).partition(is_there);
            let held = (left.iter()).all(|&(at, cell)| self.held(loader, at, cell.wall));
            if lost.is_empty() && held {
                continue;
            }
            if lost.is_empty() {
                let loot = self.roll_loot_with(form.with(part.code()), pos, None);
                self.spawn_loot(loot, pos);
            }
            let border = self.border;
            for (at, _) in left {
                let mut world = Bounded { loader, border };
                (self.updates).set_block(&mut world, at, BlockId::AIR, changes);
            }
        }
    }
}

/// The first cell of the painting `form` on the wall `wall`.
fn hung(form: Form, wall: Face) -> Option<PaintingPart> {
    form.painting().map(|part| PaintingPart {
        cell: (0, 0),
        wall,
        ..part
    })
}
