//! Doors, trapdoors and gates: opened and closed by hand.

use super::{Form, FormKind, side_code, side_name, side_of};
use crate::content::{BlockId, FRONTS, Face};
use crate::shape::{Model, Shape};

const SIDES: u8 = FRONTS.len() as u8;

/// One half of a door.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct DoorState {
    /// The side of the cell the closed leaf fills: the one of the player who placed it.
    pub side: Face,
    /// The hinge is on the right as seen by that player.
    pub right: bool,
    pub open: bool,
    pub upper: bool,
}

impl DoorState {
    pub const COUNT: u8 = SIDES * 8;

    pub fn code(self) -> u8 {
        side_code(self.side)
            + SIDES * (u8::from(self.right) + 2 * u8::from(self.open) + 4 * u8::from(self.upper))
    }

    pub fn from_code(code: u8) -> Self {
        let flags = code / SIDES;
        Self {
            side: side_of(code),
            right: flags & 1 != 0,
            open: flags & 2 != 0,
            upper: flags & 4 != 0,
        }
    }

    pub(super) fn suffix(self) -> String {
        let mut suffix = format!("__{}", side_name(self.side));
        for (set, name) in [
            (self.right, "_right"),
            (self.open, "_open"),
            (self.upper, "_upper"),
        ] {
            suffix.push_str(if set { name } else { "" });
        }
        suffix
    }

    /// The side its hinge is on.
    pub fn hinge(self) -> Face {
        let left = clockwise(self.side);
        if self.right { left.opposite() } else { left }
    }

    pub fn shape(self) -> Shape {
        let side = if self.open { self.hinge() } else { self.side };
        Shape::Model(Model::Panel(side))
    }

    /// Where the other half stands from this one.
    pub const fn toward_other(self) -> Face {
        if self.upper { Face::Down } else { Face::Up }
    }

    /// Two leaves side by side opening like shutters.
    pub fn pairs_with(self, other: Self) -> bool {
        self.side == other.side && self.right != other.right && self.upper == other.upper
    }

    pub const fn other_half(self) -> Self {
        Self {
            upper: !self.upper,
            ..self
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct TrapdoorState {
    /// The side of its hinges, against which it stands open.
    pub side: Face,
    /// Closes the top of its cell.
    pub top: bool,
    pub open: bool,
}

impl TrapdoorState {
    pub const COUNT: u8 = SIDES * 4;

    pub fn code(self) -> u8 {
        side_code(self.side) + SIDES * (u8::from(self.top) + 2 * u8::from(self.open))
    }

    pub fn from_code(code: u8) -> Self {
        Self {
            side: side_of(code),
            top: (code / SIDES) & 1 != 0,
            open: (code / SIDES) & 2 != 0,
        }
    }

    pub(super) fn suffix(self) -> String {
        let top = if self.top { "_top" } else { "" };
        let open = if self.open { "_open" } else { "" };
        format!("__{}{top}{open}", side_name(self.side))
    }

    pub fn shape(self) -> Shape {
        Shape::Model(Model::Panel(match (self.open, self.top) {
            (true, _) => self.side,
            (false, true) => Face::Up,
            (false, false) => Face::Down,
        }))
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct GateState {
    /// Where its leaves swing: away from who opens it.
    pub side: Face,
    pub open: bool,
}

impl GateState {
    pub const COUNT: u8 = SIDES * 2;

    pub fn code(self) -> u8 {
        side_code(self.side) + SIDES * u8::from(self.open)
    }

    pub fn from_code(code: u8) -> Self {
        Self {
            side: side_of(code),
            open: code / SIDES != 0,
        }
    }

    pub(super) fn suffix(self) -> String {
        let open = if self.open { "_open" } else { "" };
        format!("__{}{open}", side_name(self.side))
    }

    pub fn shape(self) -> Shape {
        Shape::Model(Model::Gate {
            side: self.side,
            open: self.open,
        })
    }

    /// Whether its posts touch the neighbour on `face` (a fence joins them).
    pub fn reaches(self, face: Face) -> bool {
        self.side.axis() != face.axis() && !matches!(face, Face::Up | Face::Down)
    }
}

impl Form {
    /// Opened if closed, closed if open; `ahead` is the side the player looks toward
    /// (gates swing away from them). `None` for what does not open.
    pub fn toggled(self, ahead: Face) -> Option<BlockId> {
        let state = match self.kind {
            FormKind::Door => {
                let door = self.door()?;
                let open = !door.open;
                DoorState { open, ..door }.code()
            }
            FormKind::Trapdoor => {
                let trapdoor = self.trapdoor()?;
                let open = !trapdoor.open;
                TrapdoorState { open, ..trapdoor }.code()
            }
            FormKind::Gate => {
                let gate = self.gate()?;
                let swings = !gate.open && ahead.axis() == gate.side.axis();
                let side = if swings { ahead } else { gate.side };
                let open = !gate.open;
                GateState { side, open }.code()
            }
            _ => return None,
        };
        Some(self.with(state))
    }

    pub fn is_open(self) -> bool {
        self.door().is_some_and(|door| door.open)
            || self.trapdoor().is_some_and(|trapdoor| trapdoor.open)
            || self.gate().is_some_and(|gate| gate.open)
    }
}

/// Seen from above, a quarter turn with the clock: north goes east.
pub(super) const fn clockwise(face: Face) -> Face {
    match face {
        Face::North => Face::East,
        Face::East => Face::South,
        Face::South => Face::West,
        Face::West => Face::North,
        other => other,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_leaf_opens_about_its_hinge() {
        let door = DoorState {
            side: Face::South,
            right: false,
            open: false,
            upper: false,
        };
        // Placed looking north: the left hand is west.
        assert_eq!(door.hinge(), Face::West);
        assert_eq!(
            DoorState {
                right: true,
                ..door
            }
            .hinge(),
            Face::East
        );
        assert_eq!(door.shape(), Shape::Model(Model::Panel(Face::South)));
        let open = DoorState { open: true, ..door };
        assert_eq!(open.shape(), Shape::Model(Model::Panel(Face::West)));
    }

    #[test]
    fn codes_come_back() {
        (0..DoorState::COUNT).for_each(|c| assert_eq!(DoorState::from_code(c).code(), c));
        (0..TrapdoorState::COUNT).for_each(|c| assert_eq!(TrapdoorState::from_code(c).code(), c));
        (0..GateState::COUNT).for_each(|c| assert_eq!(GateState::from_code(c).code(), c));
    }
}
