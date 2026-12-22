//! The loaded world as movement sees it, with the same rules as the client.

use crate::loader::ColumnLoader;
use crate::rules::BlockRules;
use strata_core::coords::BlockPos;
use strata_core::physics::{DEFAULT_SLIPPERINESS, LiquidCell, Terrain, shape_at};
use strata_core::shape::Shape;

pub struct WorldTerrain<'a> {
    pub loader: &'a ColumnLoader,
    pub rules: &'a BlockRules,
    pub border: i32,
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

    fn climbable(&self, x: i32, y: i32, z: i32) -> bool {
        (self.loader.block(BlockPos::new(x, y, z)))
            .is_some_and(|block| self.rules.is_climbable(block))
    }

    fn slipperiness(&self, x: i32, y: i32, z: i32) -> f64 {
        self.loader
            .block(BlockPos::new(x, y, z))
            .map_or(DEFAULT_SLIPPERINESS, |block| self.rules.slipperiness(block))
    }
}
