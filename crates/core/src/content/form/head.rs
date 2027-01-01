use super::{side_code, side_name, side_of};
use crate::content::{FRONTS, Face, Facing};
use crate::shape::{Model, Shape};
use std::f32::consts::TAU;

/// How many ways a head turns on the floor.
const TURNS: u8 = 16;

/// A head on the floor, or held by a wall.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum HeadState {
    /// Sixteenths of a turn from north, eastward.
    Floor(u8),
    /// The side of the wall.
    Wall(Face),
}

impl HeadState {
    pub const COUNT: u8 = TURNS + FRONTS.len() as u8;

    /// On the floor, looking toward `yaw` (radians, 0 toward -Z) as nearly as it can.
    pub fn facing(yaw: f32) -> Self {
        let turns = (yaw / TAU * f32::from(TURNS)).round();
        Self::Floor(turns.rem_euclid(f32::from(TURNS)) as u8 % TURNS)
    }

    pub fn code(self) -> u8 {
        match self {
            Self::Floor(turn) => turn % TURNS,
            Self::Wall(side) => TURNS + side_code(side),
        }
    }

    pub fn from_code(code: u8) -> Self {
        match code {
            0..TURNS => Self::Floor(code),
            _ => Self::Wall(side_of(code - TURNS)),
        }
    }

    pub(super) fn suffix(self) -> String {
        match self {
            Self::Floor(turn) => format!("__turn_{turn}"),
            Self::Wall(side) => format!("__{}_wall", side_name(side)),
        }
    }

    pub(super) fn shape(self) -> Shape {
        Shape::Model(match self {
            Self::Floor(_) => Model::Head,
            Self::Wall(side) => Model::WallHead(side),
        })
    }

    pub(super) const fn support(self) -> Face {
        match self {
            Self::Floor(_) => Face::Down,
            Self::Wall(side) => side,
        }
    }

    /// Where it looks, in radians from -Z.
    pub fn yaw(self) -> f32 {
        match self {
            Self::Floor(turn) => f32::from(turn) / f32::from(TURNS) * TAU,
            Self::Wall(side) => Facing::yaw_toward(side.opposite()),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_state_has_its_code() {
        for code in 0..HeadState::COUNT {
            assert_eq!(HeadState::from_code(code).code(), code);
        }
    }

    #[test]
    fn a_head_turns_by_sixteenths() {
        assert_eq!(HeadState::facing(0.1), HeadState::Floor(0));
        assert_eq!(HeadState::facing(-0.1), HeadState::Floor(0));
        assert_eq!(HeadState::facing(TAU * 0.25), HeadState::Floor(4));
        assert_eq!(HeadState::facing(-TAU * 0.25), HeadState::Floor(12));
        assert!((HeadState::Wall(Face::West).yaw() - TAU * 0.25).abs() < 1e-6);
    }
}
