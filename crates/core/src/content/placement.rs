//! How a block is laid when placed: fixed, along an axis, attached or facing.

use super::form::{FormKind, painting_size};
use crate::id::Identifier;
use crate::texture::ArtLayer;
use serde::Deserialize;

/// How a block turns when placed.
#[derive(Debug, Clone, PartialEq, Eq, Default, Deserialize)]
pub enum Placement {
    #[default]
    Fixed,
    /// Lies along the axis of the clicked face, like logs. The pack describes it upright.
    Axis,
    /// Half a block, lower or upper by where it is clicked; two make a whole one.
    Slab,
    /// Stairs going up where the player looks, upside down from below, with corners.
    Stairs,
    /// A wall joining the walls and whole blocks beside it.
    Wall,
    /// Two halves one above the other, opened by hand; the hinge goes to the side of a
    /// wall, or away from another door (double doors).
    Door {
        /// Texture of the upper half's sides; the block's own if absent.
        #[serde(default)]
        upper: Option<Identifier>,
    },
    /// Closes the bottom or the top of its cell, opened by hand against a side.
    Trapdoor,
    /// A gate between fences, opened by hand.
    Gate,
    /// A post joining the fences, gates and whole blocks beside it; nobody jumps over it.
    Fence,
    /// Held by a wall (`climbable` is written apart).
    Ladder,
    /// Lies along the axis of the clicked face, thin.
    Chain,
    /// On the floor or against a wall; written on.
    Sign,
    /// A cloth on a pole or against a wall, with patterns of its own.
    Banner {
        /// Texture of the side its patterns go on.
        front: Identifier,
    },
    /// Thin, on the floor.
    Carpet,
    /// Sat on.
    Chair,
    /// Joins the tables beside it in one long top.
    Table,
    /// Against a wall; shows what is put on it.
    Shelf,
    /// A painting hung on a wall, `size` cells across and up, one picture over them all.
    /// Every such block is a choice of the painting items: using one hangs the next.
    Painting { size: (u8, u8), art: Vec<ArtLayer> },
    /// Shows the plant put in it (tag `strata:potted_plants`).
    Pot,
    /// The head of a creature: on the floor, turned toward who lays it, or on a wall.
    Head,
    /// Held by the clicked block: on the floor, against a wall or under a ceiling
    /// (torches, lanterns). It drops when its support goes.
    Attached {
        /// Stands on the block below (drawn as in the pack).
        #[serde(default = "yes")]
        floor: bool,
        /// Leans against the side of a block (drawn tilted toward it).
        #[serde(default)]
        wall: bool,
        /// Hangs under the block above.
        #[serde(default)]
        ceiling: bool,
        /// Texture of the hanging variant (a lantern with its chain); the block's own if
        /// absent.
        #[serde(default)]
        ceiling_texture: Option<Identifier>,
    },
    /// Turns its front (the pack's north face) toward the player who places it
    /// (furnaces); `lit` adds a lit variant of each, switched by the server.
    Facing {
        #[serde(default)]
        lit: Option<LitDef>,
    },
}

impl Placement {
    /// The form of the placements that make one.
    pub(crate) fn form(&self) -> Option<FormKind> {
        Some(match self {
            Self::Slab => FormKind::Slab,
            Self::Stairs => FormKind::Stairs,
            Self::Wall => FormKind::Wall,
            Self::Door { .. } => FormKind::Door,
            Self::Trapdoor => FormKind::Trapdoor,
            Self::Gate => FormKind::Gate,
            Self::Fence => FormKind::Fence,
            Self::Ladder => FormKind::Ladder,
            Self::Chain => FormKind::Chain,
            Self::Sign => FormKind::Sign,
            Self::Banner { .. } => FormKind::Banner,
            Self::Carpet => FormKind::Carpet,
            Self::Chair => FormKind::Chair,
            Self::Table => FormKind::Table,
            Self::Shelf => FormKind::Shelf,
            Self::Pot => FormKind::Pot,
            Self::Head => FormKind::Head,
            Self::Painting { size, .. } => {
                let (across, up) = painting_size(*size);
                FormKind::Painting(across, up)
            }
            Self::Fixed | Self::Axis | Self::Attached { .. } | Self::Facing { .. } => return None,
        })
    }
}

/// The lit look of a facing block: another front texture and the light it gives off.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(rename = "Lit", deny_unknown_fields)]
pub struct LitDef {
    pub front: Identifier,
    #[serde(default)]
    pub light_emission: u8,
}

fn yes() -> bool {
    true
}
