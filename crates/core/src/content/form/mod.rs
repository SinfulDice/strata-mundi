//! Blocks laid in several forms by how they are placed and what surrounds them: slabs,
//! stairs, walls, doors, furniture… Each form is one block per state, side by side in the
//! registry, all sharing the item and the name of the first one; which state a cell takes
//! is worked out when it is placed, used, and each time a neighbour changes, never while
//! drawing.

mod head;
mod insert;
mod joinery;
mod painting;
mod sign;
mod slab;
mod stairs;
mod wall;

pub use head::HeadState;
pub(crate) use insert::painting_textures;
pub(super) use insert::{form_look, insert_form};
pub use joinery::{DoorState, GateState, TrapdoorState};
pub(crate) use painting::painting_size;
pub use painting::{MAX_SIDE, PaintingPart};
pub use sign::SignState;
pub use slab::Half;
pub use stairs::{Corner, StairsState};
pub use wall::WallState;

use super::block::{Axis, Face};
use super::facing::FRONTS;
use super::hit_box::Support;
use super::registry::BlockId;
use crate::shape::{Model, Shape, WallShape};

const SIDES: u8 = FRONTS.len() as u8;
/// What a fence or a table may join: every set of four sides.
const LINKS: u8 = 16;

/// Top of a chair's seat above its floor, in blocks.
pub const CHAIR_SEAT: f64 = 9.0 / 16.0;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FormKind {
    Slab,
    Stairs,
    Wall,
    Door,
    Trapdoor,
    Gate,
    Fence,
    Ladder,
    Chain,
    Sign,
    Banner,
    Carpet,
    Chair,
    Table,
    Shelf,
    Pot,
    /// The head of a creature.
    Head,
    /// So many cells across and up.
    Painting(u8, u8),
}

/// Member of a family of forms: state `state` of the blocks starting at `first`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Form {
    pub kind: FormKind,
    pub first: BlockId,
    pub state: u8,
}

fn side_code(side: Face) -> u8 {
    FRONTS.iter().position(|&f| f == side).unwrap_or(0) as u8
}

fn side_of(code: u8) -> Face {
    FRONTS[usize::from(code % SIDES)]
}

fn side_name(side: Face) -> &'static str {
    ["north", "south", "east", "west"][usize::from(side_code(side))]
}

/// Chains hang upright first.
fn chain_axis(code: u8) -> Axis {
    [Axis::Y, Axis::X, Axis::Z][usize::from(code % 3)]
}

impl FormKind {
    pub const fn states(self) -> u8 {
        match self {
            Self::Slab => Half::ALL.len() as u8,
            Self::Stairs => StairsState::COUNT,
            Self::Wall => WallState::COUNT,
            Self::Door => DoorState::COUNT,
            Self::Trapdoor => TrapdoorState::COUNT,
            Self::Gate => GateState::COUNT,
            Self::Sign | Self::Banner => SignState::COUNT,
            Self::Fence | Self::Table => LINKS,
            Self::Ladder | Self::Chair | Self::Shelf => SIDES,
            Self::Chain => 3,
            Self::Head => HeadState::COUNT,
            Self::Carpet | Self::Pot => 1,
            Self::Painting(across, up) => across * up * SIDES,
        }
    }

    pub fn shape(self, state: u8) -> Shape {
        match self {
            Self::Slab => Half::from_code(state).shape(),
            Self::Stairs => StairsState::from_code(state).shape(),
            Self::Wall => WallState::from_code(state).shape(),
            Self::Door => DoorState::from_code(state).shape(),
            Self::Trapdoor => TrapdoorState::from_code(state).shape(),
            Self::Gate => GateState::from_code(state).shape(),
            Self::Sign => SignState::from_code(state).shape(),
            Self::Banner => SignState::from_code(state).banner_shape(),
            Self::Fence => Shape::Model(Model::Fence(state)),
            Self::Table => Shape::Model(Model::Table(state)),
            Self::Ladder => Shape::Model(Model::Ladder(side_of(state))),
            Self::Chair => Shape::Model(Model::Chair(side_of(state))),
            Self::Shelf => Shape::Model(Model::Shelf(side_of(state))),
            Self::Chain => Shape::Model(Model::Chain(chain_axis(state))),
            Self::Carpet => Shape::Model(Model::Carpet),
            Self::Pot => Shape::Model(Model::Pot),
            Self::Head => HeadState::from_code(state).shape(),
            // As thin as a ladder.
            Self::Painting(..) => Shape::Model(Model::Ladder(side_of(state))),
        }
    }

    /// End of the identifier of a state, empty for the first one.
    fn suffix(self, state: u8) -> String {
        match (self, state) {
            (_, 0) => String::new(),
            (Self::Slab, _) => format!("__{}", Half::from_code(state).name()),
            (Self::Stairs, _) => StairsState::from_code(state).suffix(),
            (Self::Wall, _) => WallState::from_code(state).suffix(),
            (Self::Door, _) => DoorState::from_code(state).suffix(),
            (Self::Trapdoor, _) => TrapdoorState::from_code(state).suffix(),
            (Self::Gate, _) => GateState::from_code(state).suffix(),
            (Self::Sign | Self::Banner, _) => SignState::from_code(state).suffix(),
            (Self::Head, _) => HeadState::from_code(state).suffix(),
            (Self::Fence | Self::Table, _) => {
                let letters = ['n', 's', 'e', 'w'].into_iter().enumerate();
                let linked = letters.filter(|(side, _)| state & (1 << side) != 0);
                format!("__{}", linked.map(|(_, c)| c).collect::<String>())
            }
            (Self::Chain, _) => match chain_axis(state) {
                Axis::X => "__x".into(),
                _ => "__z".into(),
            },
            (Self::Painting(..), SIDES..) => {
                format!("__{}_{}", side_name(side_of(state)), state / SIDES)
            }
            _ => format!("__{}", side_name(side_of(state))),
        }
    }

    /// A right click does something of its own (sneaking places against it instead).
    pub const fn is_used(self) -> bool {
        matches!(
            self,
            Self::Door
                | Self::Trapdoor
                | Self::Gate
                | Self::Sign
                | Self::Chair
                | Self::Shelf
                | Self::Pot
                | Self::Painting(..)
        )
    }

    /// Things put in it by hand show on it: so many places.
    pub const fn places(self) -> usize {
        match self {
            Self::Shelf => 3,
            Self::Pot => 1,
            _ => 0,
        }
    }
}

impl Form {
    pub fn with(self, state: u8) -> BlockId {
        BlockId(self.first.0 + u16::from(state.min(self.kind.states() - 1)))
    }

    fn decoded<T>(self, kind: FormKind, state: fn(u8) -> T) -> Option<T> {
        (self.kind == kind).then(|| state(self.state))
    }

    pub fn slab(self) -> Option<Half> {
        self.decoded(FormKind::Slab, Half::from_code)
    }

    pub fn stairs(self) -> Option<StairsState> {
        self.decoded(FormKind::Stairs, StairsState::from_code)
    }

    pub fn wall(self) -> Option<WallState> {
        self.decoded(FormKind::Wall, WallState::from_code)
    }

    pub fn door(self) -> Option<DoorState> {
        self.decoded(FormKind::Door, DoorState::from_code)
    }

    pub fn trapdoor(self) -> Option<TrapdoorState> {
        self.decoded(FormKind::Trapdoor, TrapdoorState::from_code)
    }

    pub fn gate(self) -> Option<GateState> {
        self.decoded(FormKind::Gate, GateState::from_code)
    }

    pub fn sign(self) -> Option<SignState> {
        self.decoded(FormKind::Sign, SignState::from_code)
    }

    /// A banner stands or hangs like a sign.
    pub fn banner(self) -> Option<SignState> {
        self.decoded(FormKind::Banner, SignState::from_code)
    }

    pub fn head(self) -> Option<HeadState> {
        self.decoded(FormKind::Head, HeadState::from_code)
    }

    pub fn painting(self) -> Option<PaintingPart> {
        match self.kind {
            FormKind::Painting(across, up) => {
                Some(PaintingPart::from_code((across, up), self.state))
            }
            _ => None,
        }
    }

    /// The side a ladder or a shelf hangs on, or that of a chair's back.
    pub fn back(self) -> Option<Face> {
        matches!(
            self.kind,
            FormKind::Ladder | FormKind::Shelf | FormKind::Chair
        )
        .then(|| side_of(self.state))
    }

    /// The other half of a door: where it stands from this one, and its block.
    pub fn other_half(self) -> Option<(Face, BlockId)> {
        let door = self.door()?;
        Some((door.toward_other(), self.with(door.other_half().code())))
    }

    /// What must hold it.
    pub(super) fn support(self) -> Option<Support> {
        let side = match self.kind {
            FormKind::Door => (!self.door()?.upper).then_some(Face::Down)?,
            FormKind::Carpet => Face::Down,
            FormKind::Sign | FormKind::Banner => SignState::from_code(self.state).support(),
            FormKind::Head => HeadState::from_code(self.state).support(),
            FormKind::Ladder | FormKind::Shelf => self.back()?,
            _ => return None,
        };
        Some(Support::new(side, false))
    }

    /// The shape its item shows: a wall or a fence alone would be a mere post.
    pub fn item_shape(self) -> Shape {
        match self.kind {
            FormKind::Wall => Shape::Wall(WallShape {
                links: 0b1100,
                post: true,
                raised: false,
            }),
            FormKind::Fence => Shape::Model(Model::Fence(0b1100)),
            // Its front to the viewer.
            FormKind::Chair | FormKind::Shelf => self.kind.shape(side_code(Face::North)),
            FormKind::Gate => self.kind.shape(0),
            kind => kind.shape(self.state),
        }
    }

    /// How many of its item the block is worth: two for a double slab.
    pub fn items(self) -> u16 {
        if self.slab() == Some(Half::Double) {
            2
        } else {
            1
        }
    }
}
