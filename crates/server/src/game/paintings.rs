//! Paintings: using one hangs the next picture that fits the wall, whatever its size.
//! All its cells live and go together, and give one painting back.

use super::Game;
use crate::loader::{Bounded, ColumnLoader};
use strata_core::content::{BlockId, Face, Form, PaintingPart};
use strata_core::coords::{BlockPos, ColumnPos};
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
        if self.rules.paintings.is_empty() {
            return;
        }
        for index in from..changes.len() {
            let pos = changes[index].0;
            self.settle_painting(loader, pos, changes);
            for side in Face::ALL {
                self.settle_painting(loader, pos.neighbour(side), changes);
            }
        }
    }

    /// The same for paintings standing across the edge of a column that was not loaded
    /// when they lost their wall or a cell.
    pub(super) fn settle_arrived_paintings(
        &mut self,
        loader: &mut ColumnLoader,
        arrived: &[ColumnPos],
        changes: &mut Vec<BlockChange>,
    ) {
        if self.rules.paintings.is_empty() || arrived.is_empty() {
            return;
        }
        let near = |&ColumnPos { x, z }: &ColumnPos| {
            [(0, 0), (1, 0), (-1, 0), (0, 1), (0, -1)].map(|(dx, dz)| ColumnPos {
                x: x + dx,
                z: z + dz,
            })
        };
        let mut columns: Vec<ColumnPos> = arrived.iter().flat_map(near).collect();
        columns.sort_unstable_by_key(|pos| (pos.x, pos.z));
        columns.dedup();
        let hung: Vec<BlockPos> = (columns.into_iter())
            .filter_map(|pos| loader.column(pos))
            .flat_map(|column| {
                column.find(|block| self.rules.form(block).and_then(Form::painting).is_some())
            })
            .map(|(pos, _)| pos)
            .collect();
        for pos in hung {
            self.settle_painting(loader, pos, changes);
        }
    }

    fn settle_painting(
        &mut self,
        loader: &mut ColumnLoader,
        pos: BlockPos,
        changes: &mut Vec<BlockChange>,
    ) {
        let form = loader.block(pos).and_then(|block| self.rules.form(block));
        let Some((form, part)) = form.and_then(|form| Some((form, form.painting()?))) else {
            return;
        };
        let is_there = |loader: &ColumnLoader, at, cell: PaintingPart| {
            (loader.block(at)).is_none_or(|block| block == form.with(cell.code()))
        };
        let whole = part.cells(pos).all(|(at, cell)| is_there(loader, at, cell));
        if whole {
            if part
                .cells(pos)
                .all(|(at, cell)| self.held(loader, at, cell.wall))
            {
                return;
            }
            let loot = self.roll_loot_with(form.with(part.code()), pos, None);
            self.spawn_loot(loot, pos);
        }
        let border = self.border;
        for (at, cell) in part.cells(pos) {
            if loader.block(at) == Some(form.with(cell.code())) {
                let mut world = Bounded { loader, border };
                (self.updates).set_block(&mut world, at, BlockId::AIR, changes);
            }
        }
    }

    /// Which painting the cell `block` at `pos` belongs to: its first block and its
    /// bottom left corner.
    pub(super) fn whole_painting(
        &self,
        pos: BlockPos,
        block: BlockId,
    ) -> Option<(BlockId, BlockPos)> {
        let form = self.rules.form(block)?;
        let (corner, _) = form.painting()?.cells(pos).next()?;
        Some((form.first, corner))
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
