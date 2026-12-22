use crate::content::Face;
use crate::shape::Shape;

/// The part of its cell a slab fills.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Half {
    Bottom,
    Top,
    Double,
}

impl Half {
    pub const ALL: [Self; 3] = [Self::Bottom, Self::Top, Self::Double];

    pub const fn code(self) -> u8 {
        self as u8
    }

    pub fn from_code(code: u8) -> Self {
        Self::ALL
            .get(usize::from(code))
            .copied()
            .unwrap_or(Self::Bottom)
    }

    pub(super) const fn name(self) -> &'static str {
        match self {
            Self::Bottom => "bottom",
            Self::Top => "top",
            Self::Double => "double",
        }
    }

    pub const fn shape(self) -> Shape {
        match self {
            Self::Bottom => Shape::LOWER_HALF,
            Self::Top => Shape::UPPER_HALF,
            Self::Double => Shape::Full,
        }
    }

    /// The half laid against the `clicked` face of a block, at the height `upper` or not
    /// of its sides.
    pub fn laid(clicked: Face, upper: bool) -> Self {
        match clicked {
            Face::Up => Self::Bottom,
            Face::Down => Self::Top,
            _ if upper => Self::Top,
            _ => Self::Bottom,
        }
    }

    /// Whether clicking `clicked` on this half fills the rest of its own cell.
    pub fn completed_from(self, clicked: Face) -> bool {
        matches!(
            (self, clicked),
            (Self::Bottom, Face::Up) | (Self::Top, Face::Down)
        )
    }
}
