use super::{side_code, side_name, side_of};
use crate::content::{Axis, FRONTS, Face};
use crate::shape::{Model, Shape};

/// A sign on its post, or against a wall.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SignState {
    /// The side its text faces.
    pub front: Face,
    pub wall: bool,
}

impl SignState {
    pub const COUNT: u8 = FRONTS.len() as u8 * 2;

    pub fn code(self) -> u8 {
        side_code(self.front) + FRONTS.len() as u8 * u8::from(self.wall)
    }

    pub fn from_code(code: u8) -> Self {
        Self {
            front: side_of(code),
            wall: code >= FRONTS.len() as u8,
        }
    }

    pub(super) fn suffix(self) -> String {
        let wall = if self.wall { "_wall" } else { "" };
        format!("__{}{wall}", side_name(self.front))
    }

    pub fn shape(self) -> Shape {
        Shape::Model(match self.wall {
            true => Model::SignBoard(self.front.opposite()),
            false => Model::SignPost(self.front.axis() == Axis::X),
        })
    }

    pub(super) fn banner_shape(self) -> Shape {
        Shape::Model(match self.wall {
            true => Model::BannerBoard(self.front.opposite()),
            false => Model::BannerPost(self.front),
        })
    }

    pub const fn support(self) -> Face {
        if self.wall {
            self.front.opposite()
        } else {
            Face::Down
        }
    }

    /// The middle of its written face, in fractions of the cell.
    pub fn text_centre(self) -> [f64; 3] {
        let (height, depth) = if self.wall { (8.5, -6.0) } else { (11.5, 1.0) };
        self.in_front(height, depth)
    }

    /// The middle of a banner's cloth, in fractions of the cell.
    pub fn cloth_centre(self) -> [f64; 3] {
        self.in_front(9.0, if self.wall { -7.0 } else { 2.0 })
    }

    /// So many sixteenths up, and out from the middle of the cell toward the front.
    fn in_front(self, height: f64, depth: f64) -> [f64; 3] {
        let (height, depth) = (height / 16.0, depth / 16.0);
        let (x, z) = match self.front {
            Face::East => (depth, 0.0),
            Face::West => (-depth, 0.0),
            Face::South => (0.0, depth),
            _ => (0.0, -depth),
        };
        [0.5 + x, height, 0.5 + z]
    }
}
