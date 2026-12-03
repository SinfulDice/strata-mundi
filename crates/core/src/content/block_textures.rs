use super::block::Face;
use crate::id::Identifier;
use serde::Deserialize;

/// Textures of each face, written in the shortest form that fits.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
pub enum BlockTextures {
    None,
    All(Identifier),
    /// Logs, cactus: `end` on top and bottom, `side` around.
    Column {
        end: Identifier,
        side: Identifier,
    },
    TopBottomSides {
        top: Identifier,
        bottom: Identifier,
        sides: Identifier,
    },
    Faces {
        up: Identifier,
        down: Identifier,
        north: Identifier,
        south: Identifier,
        east: Identifier,
        west: Identifier,
    },
}

impl BlockTextures {
    pub fn face(&self, face: Face) -> Option<&Identifier> {
        match self {
            Self::None => None,
            Self::All(id) => Some(id),
            Self::Column { end, side } => Some(match face {
                Face::Up | Face::Down => end,
                _ => side,
            }),
            Self::TopBottomSides { top, bottom, sides } => Some(match face {
                Face::Up => top,
                Face::Down => bottom,
                _ => sides,
            }),
            Self::Faces {
                up,
                down,
                north,
                south,
                east,
                west,
            } => Some(match face {
                Face::Up => up,
                Face::Down => down,
                Face::North => north,
                Face::South => south,
                Face::East => east,
                Face::West => west,
            }),
        }
    }
}
