//! Movement (players, boats) shared by the server (authoritative) and the client (prediction):
//! the same code on both sides, so they agree tick after tick.

mod aabb;
mod abilities;
mod boat;
mod body;
mod item;
mod swim;

pub use aabb::Aabb;
pub use abilities::{AbilityState, Dash, Mobility};
pub use boat::{
    BoatBody, BoatControls, BoatHandling, BoxSize, DEFAULT_SLIPPERINESS, liquid_surface, step_boat,
};
pub use body::{Body, EYE_HEIGHT, HEIGHT, MoveInput, MovementSettings, TICK, WIDTH, step};
pub use item::{ItemBody, step_item};
pub use swim::LiquidCell;

use crate::coords::{BlockPos, WORLD_HEIGHT};
use crate::shape::Shape;

/// The world as movement sees it: what stops a body, and what it can swim in.
pub trait Terrain {
    fn solid(&self, x: i32, y: i32, z: i32) -> bool;

    /// What the block stops bodies with: the whole cell unless it says otherwise.
    fn shape(&self, x: i32, y: i32, z: i32) -> Shape {
        self.solid(x, y, z).into()
    }

    fn liquid(&self, _x: i32, _y: i32, _z: i32) -> Option<LiquidCell> {
        None
    }

    /// Fraction of a sliding speed kept per tick on this block (boats; ice slides).
    fn slipperiness(&self, _x: i32, _y: i32, _z: i32) -> f64 {
        DEFAULT_SLIPPERINESS
    }

    /// A rope or a ladder: a body inside climbs.
    fn climbable(&self, _x: i32, _y: i32, _z: i32) -> bool {
        false
    }
}

/// What stops a moving box: a solidity test, or the shape of each block.
pub trait Solids {
    fn at(&self, x: i32, y: i32, z: i32) -> Shape;
}

impl<S: Into<Shape>, F: Fn(i32, i32, i32) -> S> Solids for F {
    fn at(&self, x: i32, y: i32, z: i32) -> Shape {
        self(x, y, z).into()
    }
}

/// A plain solidity test is a world without liquids.
impl<F: Fn(i32, i32, i32) -> bool> Terrain for F {
    fn solid(&self, x: i32, y: i32, z: i32) -> bool {
        self(x, y, z)
    }
}

/// A world given by three lookups: shapes (or solidity), liquids and what is climbed.
pub struct TerrainFns<S, L, C> {
    pub solid: S,
    pub liquid: L,
    pub climbable: C,
}

impl<S, L, C> Terrain for TerrainFns<S, L, C>
where
    S: Solids,
    L: Fn(i32, i32, i32) -> Option<LiquidCell>,
    C: Fn(i32, i32, i32) -> bool,
{
    fn climbable(&self, x: i32, y: i32, z: i32) -> bool {
        (self.climbable)(x, y, z)
    }

    fn solid(&self, x: i32, y: i32, z: i32) -> bool {
        !self.shape(x, y, z).is_empty()
    }

    fn shape(&self, x: i32, y: i32, z: i32) -> Shape {
        self.solid.at(x, y, z)
    }

    fn liquid(&self, x: i32, y: i32, z: i32) -> Option<LiquidCell> {
        (self.liquid)(x, y, z)
    }
}

/// What counts as solid for movement, the same on both sides: below the world and beyond
/// the border is solid, above it is air. `block` tells whether a loaded block stops
/// movement, `None` when its column is not loaded (solid, so nobody falls through a world
/// that has not arrived yet).
pub fn solid_at(pos: BlockPos, border: i32, block: impl Fn(BlockPos) -> Option<bool>) -> bool {
    !shape_at(pos, border, |pos| block(pos).map(Shape::from)).is_empty()
}

/// `solid_at` with the shape of each block.
pub fn shape_at(pos: BlockPos, border: i32, block: impl Fn(BlockPos) -> Option<Shape>) -> Shape {
    if pos.y < 0 || !pos.is_inside_border(border) {
        return Shape::Full;
    }
    if pos.y >= WORLD_HEIGHT {
        return Shape::Empty;
    }
    block(pos).unwrap_or(Shape::Full)
}
