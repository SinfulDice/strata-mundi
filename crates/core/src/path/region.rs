use super::{Grid, PathBlock, PathBlocks};
use crate::chunk::Column;
use crate::coords::{BlockPos, ColumnPos, SECTION_SIZE, WORLD_HEIGHT};
use glam::DVec3;
use std::sync::Arc;

/// The columns around a place, as they were when it was taken: cheap to take (shared, not
/// copied) and safe to read from another thread.
#[derive(Debug, Clone)]
pub struct Region {
    first: ColumnPos,
    across: i32,
    columns: Vec<Option<Arc<Column>>>,
    blocks: Arc<PathBlocks>,
    border: i32,
}

impl Region {
    /// The columns within `reach` blocks of `center`; those `column` does not give are walls.
    pub fn around(
        center: DVec3,
        reach: f64,
        (blocks, border): (Arc<PathBlocks>, i32),
        column: impl Fn(ColumnPos) -> Option<Arc<Column>>,
    ) -> Self {
        let at = |x: f64, z: f64| BlockPos::new(x.floor() as i32, 0, z.floor() as i32).column();
        let first = at(center.x - reach, center.z - reach);
        let last = at(center.x + reach, center.z + reach);
        let across = (last.x - first.x).max(last.z - first.z) + 1;
        let places = (0..across).flat_map(|z| (0..across).map(move |x| (x, z)));
        let columns = places
            .map(|(x, z)| {
                column(ColumnPos {
                    x: first.x + x,
                    z: first.z + z,
                })
            })
            .collect();
        Self {
            first,
            across,
            columns,
            blocks,
            border,
        }
    }
}

impl Region {
    fn column(&self, x: i32, z: i32) -> Option<&Column> {
        let column = BlockPos::new(x, 0, z).column();
        let (across, down) = (column.x - self.first.x, column.z - self.first.z);
        let known = 0..self.across;
        if !known.contains(&across) || !known.contains(&down) {
            return None;
        }
        self.columns
            .get((down * self.across + across) as usize)?
            .as_deref()
    }
}

impl Grid for Region {
    fn is_harmless(&self, x: i32, y: i32, z: i32) -> bool {
        let section = self.column(x, z).and_then(|column| {
            let index = usize::try_from(y.div_euclid(SECTION_SIZE)).ok()?;
            column.section(index)
        });
        section.is_none_or(|section| {
            let mut blocks = section.palette().iter();
            blocks.all(|&block| !self.blocks.get(block).harm)
        })
    }

    fn block(&self, x: i32, y: i32, z: i32) -> PathBlock {
        if y >= WORLD_HEIGHT {
            return PathBlock::AIR;
        }
        if y < 0 || !BlockPos::new(x, y, z).is_inside_border(self.border) {
            return PathBlock::WALL;
        }
        let Some(column) = self.column(x, z) else {
            return PathBlock::WALL;
        };
        // A creature right beside a column not loaded waits for it: nobody walks there.
        let (left, back) = (x.rem_euclid(SECTION_SIZE), z.rem_euclid(SECTION_SIZE));
        let beside = |local: i32| match local {
            0 => -1,
            local if local == SECTION_SIZE - 1 => 1,
            _ => 0,
        };
        let (dx, dz) = (beside(left), beside(back));
        let open = |x: i32, z: i32| self.column(x, z).is_some();
        if (dx != 0 && !open(x + dx, z)) || (dz != 0 && !open(x, z + dz)) {
            return PathBlock::WALL;
        }
        let (x, z) = (left, back);
        self.blocks.get(column.get(x as u32, y, z as u32))
    }
}
