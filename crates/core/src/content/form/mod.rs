//! Blocks laid in several forms by how they are placed and what surrounds them: slabs,
//! stairs, walls. Each form is one block per state, side by side in the registry, all
//! sharing the item and the name of the first one; which state a cell takes is worked
//! out when it is placed and each time a neighbour changes, never while drawing.

mod slab;
mod stairs;
mod wall;

pub use slab::Half;
pub use stairs::{Corner, StairsState};
pub use wall::WallState;

use super::block::Block;
use super::registry::{BlockId, Registry};
use crate::id::Identifier;
use crate::shape::{Shape, WallShape};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FormKind {
    Slab,
    Stairs,
    Wall,
}

/// Member of a family of forms: state `state` of the blocks starting at `first`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Form {
    pub kind: FormKind,
    pub first: BlockId,
    pub state: u8,
}

impl FormKind {
    pub const fn states(self) -> u8 {
        match self {
            Self::Slab => Half::ALL.len() as u8,
            Self::Stairs => StairsState::COUNT,
            Self::Wall => WallState::COUNT,
        }
    }

    pub fn shape(self, state: u8) -> Shape {
        match self {
            Self::Slab => Half::from_code(state).shape(),
            Self::Stairs => StairsState::from_code(state).shape(),
            Self::Wall => WallState::from_code(state).shape(),
        }
    }

    /// End of the identifier of a state, empty for the first one.
    fn suffix(self, state: u8) -> String {
        match (self, state) {
            (_, 0) => String::new(),
            (Self::Slab, _) => format!("__{}", Half::from_code(state).name()),
            (Self::Stairs, _) => StairsState::from_code(state).suffix(),
            (Self::Wall, _) => WallState::from_code(state).suffix(),
        }
    }
}

impl Form {
    pub fn with(self, state: u8) -> BlockId {
        BlockId(self.first.0 + u16::from(state.min(self.kind.states() - 1)))
    }

    pub fn slab(self) -> Option<Half> {
        (self.kind == FormKind::Slab).then(|| Half::from_code(self.state))
    }

    pub fn stairs(self) -> Option<StairsState> {
        (self.kind == FormKind::Stairs).then(|| StairsState::from_code(self.state))
    }

    pub fn wall(self) -> Option<WallState> {
        (self.kind == FormKind::Wall).then(|| WallState::from_code(self.state))
    }

    /// The shape its item shows: a wall alone would be a mere post.
    pub fn item_shape(self) -> Shape {
        match self.kind {
            FormKind::Wall => Shape::Wall(WallShape {
                links: 0b1100,
                post: true,
                raised: false,
            }),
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

/// Registers every state of the form: the first one under `id`, the others under
/// `<name>__<state>`, without an item. `false` when a name is taken or the registry full.
pub(super) fn insert_form(
    blocks: &mut Registry<BlockId, Block>,
    id: &Identifier,
    block: Block,
    kind: FormKind,
) -> bool {
    let names = (0..kind.states()).map(|state| {
        Identifier::new(
            id.namespace(),
            &format!("{}{}", id.name(), kind.suffix(state)),
        )
    });
    let Some(ids) = names
        .collect::<Result<Vec<_>, _>>()
        .ok()
        .filter(|ids| ids.iter().all(|id| blocks.key(id).is_none()))
        .filter(|ids| blocks.len() + ids.len() <= usize::from(u16::MAX) + 1)
    else {
        return false;
    };
    let first = BlockId(blocks.len() as u16);
    for (state, id) in (0..kind.states()).zip(ids) {
        let shape = kind.shape(state);
        let variant = Block {
            shape,
            // Light goes through the open part of the cell; the covered sides stop it.
            light_opacity: if shape.is_full() {
                block.light_opacity
            } else {
                0
            },
            has_item: block.has_item && state == 0,
            form: Some(Form { kind, first, state }),
            ..block.clone()
        };
        blocks.insert(id, variant);
    }
    true
}
