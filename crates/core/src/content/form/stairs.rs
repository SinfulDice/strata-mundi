use crate::content::{FRONTS, Face};
use crate::shape::Shape;

/// How the high part of stairs turns to join its neighbours; left and right as seen by
/// someone going up.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Corner {
    Straight,
    InnerLeft,
    InnerRight,
    OuterLeft,
    OuterRight,
}

impl Corner {
    pub const ALL: [Self; 5] = [
        Self::Straight,
        Self::InnerLeft,
        Self::InnerRight,
        Self::OuterLeft,
        Self::OuterRight,
    ];

    const fn suffix(self) -> &'static str {
        match self {
            Self::Straight => "",
            Self::InnerLeft => "_inner_left",
            Self::InnerRight => "_inner_right",
            Self::OuterLeft => "_outer_left",
            Self::OuterRight => "_outer_right",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct StairsState {
    /// The side they go up to, where the block is whole.
    pub rise: Face,
    /// Upside down, under a ceiling.
    pub top: bool,
    pub corner: Corner,
}

impl StairsState {
    pub const COUNT: u8 = (FRONTS.len() * 2 * Corner::ALL.len()) as u8;

    pub fn code(self) -> u8 {
        let rise = FRONTS.iter().position(|&f| f == self.rise).unwrap_or(0) as u8;
        (rise * 2 + u8::from(self.top)) * Corner::ALL.len() as u8 + self.corner as u8
    }

    pub fn from_code(code: u8) -> Self {
        let corners = Corner::ALL.len() as u8;
        Self {
            rise: FRONTS[usize::from(code / corners / 2) % FRONTS.len()],
            top: (code / corners) % 2 == 1,
            corner: Corner::ALL[usize::from(code % corners)],
        }
    }

    pub(super) fn suffix(self) -> String {
        let rise = ["north", "south", "east", "west"]
            [FRONTS.iter().position(|&f| f == self.rise).unwrap_or(0)];
        let half = if self.top { "_top" } else { "" };
        format!("__{rise}{half}{}", self.corner.suffix())
    }

    pub fn shape(self) -> Shape {
        let (back, left) = (quarters(self.rise), quarters(left_of(self.rise)));
        let step = match self.corner {
            Corner::Straight => back,
            Corner::InnerLeft => back | left,
            Corner::InnerRight => back | (left ^ 15),
            Corner::OuterLeft => back & left,
            Corner::OuterRight => back & (left ^ 15),
        };
        let mask = if self.top {
            0xf0 | step
        } else {
            0x0f | (step << 4)
        };
        Shape::Octants(mask)
    }

    /// The corner made with the stairs around (`None` where there are none), like
    /// Minecraft: the stairs behind make an outer corner, those in front an inner one,
    /// unless the same stairs go on at the side.
    pub fn joined(self, around: impl Fn(Face) -> Option<StairsState>) -> Self {
        let same_half = |face: Face| around(face).filter(|other| other.top == self.top);
        let goes_on = |side: Face| same_half(side).is_some_and(|other| other.rise == self.rise);
        let turned = |other: StairsState| other.rise.axis() != self.rise.axis();
        let is_left = |other: StairsState| other.rise == left_of(self.rise);
        let behind =
            same_half(self.rise).filter(|&other| turned(other) && !goes_on(other.rise.opposite()));
        let ahead =
            same_half(self.rise.opposite()).filter(|&other| turned(other) && !goes_on(other.rise));
        let corner = match (behind, ahead) {
            (Some(other), _) if is_left(other) => Corner::OuterLeft,
            (Some(_), _) => Corner::OuterRight,
            (None, Some(other)) if is_left(other) => Corner::InnerLeft,
            (None, Some(_)) => Corner::InnerRight,
            (None, None) => Corner::Straight,
        };
        Self { corner, ..self }
    }
}

/// Quarters of a layer (bit `2·z + x`) along the side `face`.
const fn quarters(face: Face) -> u8 {
    match face {
        Face::North => 0b0011,
        Face::South => 0b1100,
        Face::East => 0b1010,
        _ => 0b0101,
    }
}

/// A quarter turn against the clock, seen from above.
pub(super) const fn left_of(face: Face) -> Face {
    match face {
        Face::North => Face::West,
        Face::West => Face::South,
        Face::South => Face::East,
        _ => Face::North,
    }
}
