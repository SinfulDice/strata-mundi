//! What a path needs to know of a block.

use crate::content::{BlockId, Content};
use crate::physics::Climb;
use crate::shape::Shape;

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct PathBlock {
    /// What it stops bodies with.
    pub shape: Shape,
    /// Its shape once opened, for a closed door or gate.
    pub opened: Option<Shape>,
    /// Height of the liquid in it, in sixteenths; 0 for none.
    pub liquid: u8,
    /// Hurts whoever touches it.
    pub harm: bool,
    pub climb: Option<Climb>,
}

impl PathBlock {
    pub const AIR: Self = Self {
        shape: Shape::Empty,
        opened: None,
        liquid: 0,
        harm: false,
        climb: None,
    };
    /// Also what is not loaded.
    pub const WALL: Self = Self {
        shape: Shape::Full,
        ..Self::AIR
    };

    pub(super) fn is_water(&self) -> bool {
        self.liquid > 0 && !self.harm
    }
}

/// The blocks as paths see them.
pub trait Grid {
    fn block(&self, x: i32, y: i32, z: i32) -> PathBlock;

    /// Nothing hurts in the whole section around this block, for sure.
    fn is_harmless(&self, _x: i32, _y: i32, _z: i32) -> bool {
        false
    }
}

impl<F: Fn(i32, i32, i32) -> PathBlock> Grid for F {
    fn block(&self, x: i32, y: i32, z: i32) -> PathBlock {
        self(x, y, z)
    }
}

/// By `BlockId`.
#[derive(Debug, Clone, Default)]
pub struct PathBlocks(Vec<PathBlock>);

impl PathBlocks {
    pub fn new(content: &Content) -> Self {
        let liquids = content.liquids();
        let blocks = content.blocks.iter().zip(liquids);
        let known = blocks.map(|((id, _, block), liquid)| {
            let form = (block.form)
                .filter(|form| (form.door().is_some() || form.gate().is_some()) && !form.is_open());
            let opened = form
                .and_then(|form| form.toggled(crate::content::Face::North))
                .and_then(|open| content.blocks.get(open))
                .map(|open| open.barrier());
            PathBlock {
                shape: block.barrier(),
                opened,
                liquid: liquid.map_or(0, |cell| (cell.surface * 16.0) as u8),
                harm: content.survival.contact(id).is_some(),
                climb: block.climb(),
            }
        });
        Self(known.collect())
    }

    pub fn get(&self, block: BlockId) -> PathBlock {
        (self.0.get(usize::from(block.0))).map_or(PathBlock::AIR, |known| *known)
    }
}
