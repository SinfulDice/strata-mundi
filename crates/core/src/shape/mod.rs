//! Shapes of blocks that do not fill their cell (slabs, stairs, walls, joinery,
//! furniture): one description drives the mesh, the collision, the aim, the outline and
//! the light. Every shape is
//! measured once (`geometry`) and shared by all the blocks that have it.

mod geometry;
mod models;
#[cfg(test)]
#[allow(clippy::unwrap_used)]
mod tests;

pub use geometry::{Edge, FaceRect};
pub use models::Model;

use crate::content::Face;
use geometry::Geometry;
use std::sync::LazyLock;

/// Sixteenths in a block, the unit of every shape.
pub const UNIT: u8 = 16;
/// How high a wall stops bodies, in sixteenths: nobody jumps over it.
const WALL_BARRIER: u8 = 24;

/// What a block fills of its cell.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Hash)]
pub enum Shape {
    Empty,
    #[default]
    Full,
    /// Eighths of the cell: bit `4·y + 2·z + x`, each 0 (west, down, north) or 1.
    Octants(u8),
    Wall(WallShape),
    Model(Model),
}

/// A wall: a post in the middle, and an arm toward each linked side.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct WallShape {
    /// Bits north 1, south 2, east 4, west 8.
    pub links: u8,
    pub post: bool,
    /// Something lies on top: the arms reach the top of the cell.
    pub raised: bool,
}

/// Box in sixteenths of a block.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Cuboid {
    pub min: [u8; 3],
    pub max: [u8; 3],
}

impl Cuboid {
    pub const fn new(min: [u8; 3], max: [u8; 3]) -> Self {
        Self { min, max }
    }

    /// Fractions of a block.
    pub fn bounds(&self) -> ([f64; 3], [f64; 3]) {
        let fraction = |c: u8| f64::from(c) / f64::from(UNIT);
        (self.min.map(fraction), self.max.map(fraction))
    }
}

impl From<bool> for Shape {
    fn from(solid: bool) -> Self {
        if solid { Self::Full } else { Self::Empty }
    }
}

const WALLS: usize = 64;
const FIRST_WALL: usize = 2 + 256;
const FIRST_MODEL: usize = FIRST_WALL + WALLS;

static GEOMETRIES: LazyLock<Vec<Geometry>> = LazyLock::new(|| {
    let octants = (0..=u8::MAX).map(Shape::Octants);
    let walls = (0..WALLS as u8).map(|code| {
        Shape::Wall(WallShape {
            links: code & 15,
            post: code & 16 != 0,
            raised: code & 32 != 0,
        })
    });
    ([Shape::Empty, Shape::Full].into_iter())
        .chain(octants)
        .chain(walls)
        .chain(Model::all().map(Shape::Model))
        .map(|shape| Geometry::of(shape.build()))
        .collect()
});

impl Shape {
    /// The lower and upper halves of the cell.
    pub const LOWER_HALF: Self = Self::Octants(0x0f);
    pub const UPPER_HALF: Self = Self::Octants(0xf0);

    fn index(self) -> usize {
        match self {
            Self::Empty => 0,
            Self::Full => 1,
            Self::Octants(mask) => 2 + usize::from(mask),
            Self::Wall(wall) => {
                let code =
                    (wall.links & 15) | (u8::from(wall.post) << 4) | (u8::from(wall.raised) << 5);
                FIRST_WALL + usize::from(code)
            }
            Self::Model(model) => FIRST_MODEL + model.index(),
        }
    }

    fn geometry(self) -> &'static Geometry {
        static NOTHING: LazyLock<Geometry> = LazyLock::new(|| Geometry::of(Vec::new()));
        GEOMETRIES.get(self.index()).unwrap_or(&NOTHING)
    }

    fn build(self) -> Vec<Cuboid> {
        match self {
            Self::Empty => Vec::new(),
            Self::Full => vec![Cuboid::new([0; 3], [UNIT; 3])],
            Self::Octants(mask) => octant_boxes(mask),
            Self::Wall(wall) => wall_boxes(wall),
            Self::Model(model) => model.boxes(),
        }
    }

    pub fn is_full(self) -> bool {
        matches!(self, Self::Full | Self::Octants(0xff))
    }

    pub fn is_empty(self) -> bool {
        matches!(self, Self::Empty | Self::Octants(0))
    }

    /// Boxes that fill the shape, touching but never overlapping for eighths.
    pub fn boxes(self) -> &'static [Cuboid] {
        &self.geometry().boxes
    }

    /// `boxes` as they stop bodies: walls and fences reach half a block above their cell.
    pub fn barrier(self) -> impl Iterator<Item = Cuboid> {
        let raise = self.overflows();
        self.boxes().iter().map(move |&cuboid| {
            let mut cuboid = cuboid;
            if raise {
                cuboid.max[1] = WALL_BARRIER;
            }
            cuboid
        })
    }

    /// Whether `barrier` goes above the cell.
    pub fn overflows(self) -> bool {
        match self {
            Self::Wall(_) => true,
            Self::Model(model) => model.is_tall(),
            _ => false,
        }
    }

    /// Visible faces, those between two boxes of the shape left out.
    pub fn faces(self) -> &'static [FaceRect] {
        &self.geometry().faces
    }

    /// Outline: the edges where two faces of the shape meet.
    pub fn edges(self) -> &'static [Edge] {
        &self.geometry().edges
    }

    /// Whether the shape covers the whole of the cell's side `face`.
    pub fn covers(self, face: Face) -> bool {
        self.geometry().covered & (1 << face.index()) != 0
    }

    /// Sides entirely covered, as bits by `Face::index`.
    pub fn covered(self) -> u8 {
        self.geometry().covered
    }

    /// Whether the shape hides `rect` of its own side `face` (coordinates as `FaceRect`).
    pub fn hides(self, face: Face, rect: [u8; 4]) -> bool {
        let rows = &self.geometry().cover[face.index()];
        let [a0, b0, a1, b1] = rect;
        let wanted = row_bits(a0, a1);
        (b0..b1).all(|b| {
            rows.get(usize::from(b))
                .is_some_and(|row| row & wanted == wanted)
        })
    }

    /// Whether something may stand on, hang under or lean against the side `face`: its
    /// middle touches the edge of the cell. The top of a wall holds a torch.
    pub fn holds(self, face: Face) -> bool {
        match (self, face) {
            (Self::Wall(_) | Self::Model(Model::Fence(_)), Face::Up | Face::Down) => true,
            (Self::Model(Model::Chain(axis)), _) => axis == face.axis(),
            _ => self.hides(face, [7, 7, 9, 9]),
        }
    }

    /// Whether the point (fractions of the cell) is inside.
    pub fn contains(self, point: [f64; 3]) -> bool {
        match self {
            Self::Empty => false,
            Self::Full => true,
            _ => self.boxes().iter().any(|cuboid| {
                let (min, max) = cuboid.bounds();
                (0..3).all(|i| (min[i]..max[i]).contains(&point[i]))
            }),
        }
    }
}

/// Bits `from` to `to` (not included) of a row of a cover.
fn row_bits(from: u8, to: u8) -> u16 {
    (from..to.min(16)).fold(0, |bits, a| bits | (1 << a))
}

/// The two layers of eighths, each cut in as few boxes as possible.
fn octant_boxes(mask: u8) -> Vec<Cuboid> {
    if mask == 0xff {
        return vec![Cuboid::new([0; 3], [UNIT; 3])];
    }
    let mut boxes = Vec::new();
    for (layer, y) in [(mask & 15, 0), (mask >> 4, 8)] {
        // [x0, z0, x1, z1] in eighths.
        let quads: &[[u8; 4]] = match layer {
            0 => &[],
            0b1111 => &[[0, 0, 2, 2]],
            0b0011 => &[[0, 0, 2, 1]],
            0b1100 => &[[0, 1, 2, 2]],
            0b0101 => &[[0, 0, 1, 2]],
            0b1010 => &[[1, 0, 2, 2]],
            0b0001 => &[[0, 0, 1, 1]],
            0b0010 => &[[1, 0, 2, 1]],
            0b0100 => &[[0, 1, 1, 2]],
            0b1000 => &[[1, 1, 2, 2]],
            0b0111 => &[[0, 0, 2, 1], [0, 1, 1, 2]],
            0b1011 => &[[0, 0, 2, 1], [1, 1, 2, 2]],
            0b1101 => &[[0, 1, 2, 2], [0, 0, 1, 1]],
            0b1110 => &[[0, 1, 2, 2], [1, 0, 2, 1]],
            0b0110 => &[[1, 0, 2, 1], [0, 1, 1, 2]],
            _ => &[[0, 0, 1, 1], [1, 1, 2, 2]],
        };
        boxes.extend(
            quads
                .iter()
                .map(|&[x0, z0, x1, z1]| Cuboid::new([x0 * 8, y, z0 * 8], [x1 * 8, y + 8, z1 * 8])),
        );
    }
    boxes
}

/// Post 8 wide, arms 6 wide and 14 high (16 when raised).
fn wall_boxes(wall: WallShape) -> Vec<Cuboid> {
    let top = if wall.raised { UNIT } else { 14 };
    // Without a post, the two arms of a straight wall meet in the middle.
    let (near, far) = if wall.post { (4, 12) } else { (8, 8) };
    let arms = [
        Cuboid::new([5, 0, 0], [11, top, near]),
        Cuboid::new([5, 0, far], [11, top, UNIT]),
        Cuboid::new([far, 0, 5], [UNIT, top, 11]),
        Cuboid::new([0, 0, 5], [near, top, 11]),
    ];
    let post = (wall.post).then_some(Cuboid::new([4, 0, 4], [12, UNIT, 12]));
    let linked = (arms.into_iter().enumerate())
        .filter(|(side, _)| wall.links & (1 << side) != 0)
        .map(|(_, arm)| arm);
    post.into_iter().chain(linked).collect()
}
