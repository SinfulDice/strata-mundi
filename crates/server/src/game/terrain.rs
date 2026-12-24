//! The loaded world as movement sees it, with the same rules as the client.

use crate::loader::ColumnLoader;
use crate::rules::BlockRules;
use strata_core::coords::{BlockPos, ColumnPos};
use strata_core::physics::{Aabb, Climb, DEFAULT_SLIPPERINESS, LiquidCell, Terrain, shape_at};
use strata_core::shape::Shape;

pub struct WorldTerrain<'a> {
    pub loader: &'a ColumnLoader,
    pub rules: &'a BlockRules,
    pub border: i32,
}

impl WorldTerrain<'_> {
    /// Whether every column within a block of the box is loaded.
    pub fn loaded_around(&self, space: &Aabb) -> bool {
        let (min, max) = ((space.min - 1.0).floor(), (space.max + 1.0).floor());
        let column = |x: f64, z: f64| BlockPos::new(x as i32, 0, z as i32).column();
        let (first, last) = (column(min.x, min.z), column(max.x, max.z));
        (first.x..=last.x)
            .all(|x| (first.z..=last.z).all(|z| self.loader.column(ColumnPos { x, z }).is_some()))
    }
}

impl Terrain for WorldTerrain<'_> {
    fn solid(&self, x: i32, y: i32, z: i32) -> bool {
        !self.shape(x, y, z).is_empty()
    }

    fn shape(&self, x: i32, y: i32, z: i32) -> Shape {
        shape_at(BlockPos::new(x, y, z), self.border, |pos| {
            self.loader.block(pos).map(|block| self.rules.shape(block))
        })
    }

    fn liquid(&self, x: i32, y: i32, z: i32) -> Option<LiquidCell> {
        let block = self.loader.block(BlockPos::new(x, y, z))?;
        self.rules.liquid(block)
    }

    fn climb(&self, x: i32, y: i32, z: i32) -> Option<Climb> {
        self.rules.climb(self.loader.block(BlockPos::new(x, y, z))?)
    }

    fn slipperiness(&self, x: i32, y: i32, z: i32) -> f64 {
        self.loader
            .block(BlockPos::new(x, y, z))
            .map_or(DEFAULT_SLIPPERINESS, |block| self.rules.slipperiness(block))
    }
}
