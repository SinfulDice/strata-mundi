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

    pub const fn support(self) -> Face {
        if self.wall {
            self.front.opposite()
        } else {
            Face::Down
        }
    }

    /// The middle of its written face, in fractions of the cell.
    pub fn text_centre(self) -> [f64; 3] {
        let (height, depth) = if self.wall {
            (8.5 / 16.0, -6.0 / 16.0)
        } else {
            (11.5 / 16.0, 1.0 / 16.0)
        };
        let (x, z) = match self.front {
            Face::East => (depth, 0.0),
            Face::West => (-depth, 0.0),
            Face::South => (0.0, depth),
            _ => (0.0, -depth),
        };
        [0.5 + x, height, 0.5 + z]
    }
}
