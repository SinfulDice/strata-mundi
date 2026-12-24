//! The loaded world as movement sees it, with the same rules as the client.

use crate::loader::ColumnLoader;
use crate::rules::BlockRules;
use std::cell::Cell;
use strata_core::chunk::Column;
use strata_core::content::BlockId;
use strata_core::coords::{BlockPos, ColumnPos, SECTION_SIZE, WORLD_HEIGHT};
use strata_core::path::{Grid, PathBlock};
use strata_core::physics::{Aabb, Climb, DEFAULT_SLIPPERINESS, LiquidCell, Terrain, shape_at};
use strata_core::shape::Shape;

pub struct WorldTerrain<'a> {
    loader: &'a ColumnLoader,
    rules: &'a BlockRules,
    border: i32,
    /// The last column read: a body asks for the same one many times over.
    last: Cell<Option<(ColumnPos, Option<&'a Column>)>>,
}

impl<'a> WorldTerrain<'a> {
    pub fn new(loader: &'a ColumnLoader, rules: &'a BlockRules, border: i32) -> Self {
        Self {
            loader,
            rules,
            border,
            last: Cell::new(None),
        }
    }

    fn column(&self, pos: ColumnPos) -> Option<&'a Column> {
        if let Some((_, column)) = self.last.get().filter(|(last, _)| *last == pos) {
            return column;
        }
        let column = self.loader.column(pos);
        self.last.set(Some((pos, column)));
        column
    }

    /// `None` when the column is not loaded.
    pub fn block_at(&self, pos: BlockPos) -> Option<BlockId> {
        let (x, z) = (
            pos.x.rem_euclid(SECTION_SIZE),
            pos.z.rem_euclid(SECTION_SIZE),
        );
        Some(self.column(pos.column())?.get(x as u32, pos.y, z as u32))
    }

    /// Whether every column within a block of the box is loaded.
    pub fn loaded_around(&self, space: &Aabb) -> bool {
        let (min, max) = ((space.min - 1.0).floor(), (space.max + 1.0).floor());
        let column = |x: f64, z: f64| BlockPos::new(x as i32, 0, z as i32).column();
        let (first, last) = (column(min.x, min.z), column(max.x, max.z));
        (first.x..=last.x)
            .all(|x| (first.z..=last.z).all(|z| self.column(ColumnPos { x, z }).is_some()))
    }
}

impl Terrain for WorldTerrain<'_> {
    fn solid(&self, x: i32, y: i32, z: i32) -> bool {
        !self.shape(x, y, z).is_empty()
    }

    fn shape(&self, x: i32, y: i32, z: i32) -> Shape {
        shape_at(BlockPos::new(x, y, z), self.border, |pos| {
            self.block_at(pos).map(|block| self.rules.shape(block))
        })
    }

    fn liquid(&self, x: i32, y: i32, z: i32) -> Option<LiquidCell> {
        let block = self.block_at(BlockPos::new(x, y, z))?;
        self.rules.liquid(block)
    }

    fn climb(&self, x: i32, y: i32, z: i32) -> Option<Climb> {
        self.rules.climb(self.block_at(BlockPos::new(x, y, z))?)
    }

    fn slipperiness(&self, x: i32, y: i32, z: i32) -> f64 {
        self.block_at(BlockPos::new(x, y, z))
            .map_or(DEFAULT_SLIPPERINESS, |block| self.rules.slipperiness(block))
    }
}

impl Grid for WorldTerrain<'_> {
    fn block(&self, x: i32, y: i32, z: i32) -> PathBlock {
        let pos = BlockPos::new(x, y, z);
        if y >= WORLD_HEIGHT {
            return PathBlock::AIR;
        }
        let known = pos
            .is_valid(self.border)
            .then(|| self.block_at(pos))
            .flatten();
        known.map_or(PathBlock::WALL, |block| self.rules.paths().get(block))
    }
}
