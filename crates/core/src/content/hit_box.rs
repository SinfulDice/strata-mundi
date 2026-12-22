//! Where the aim stops on a block, and what holds a block up.

use super::attached::Attachment;
use super::block::Face;
use crate::shape::Shape;

/// Box inside a block, in fractions of the block (0 to 1 on each axis).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct HitBox {
    pub min: [f64; 3],
    pub max: [f64; 3],
}

impl HitBox {
    pub const FULL: Self = Self {
        min: [0.0; 3],
        max: [1.0; 3],
    };
    /// Narrower and lower than a cube, so the aim slips past plants at their edges.
    pub const PLANT: Self = Self {
        min: [0.125, 0.0, 0.125],
        max: [0.875, 0.8125, 0.875],
    };
    /// Lantern under a ceiling, chain included.
    pub const HANGING: Self = Self {
        min: [0.3125, 0.1875, 0.3125],
        max: [0.6875, 1.0, 0.6875],
    };
    /// Torch leaning on a north wall (-Z); the other walls turn it.
    const WALL_NORTH: Self = Self {
        min: [0.3125, 0.1875, 0.0],
        max: [0.6875, 0.875, 0.5],
    };

    pub(super) fn attached(attachment: Attachment) -> Self {
        match attachment.support {
            Face::Down => Self::PLANT,
            Face::Up => Self::HANGING,
            wall => Self::WALL_NORTH.turned_toward(wall),
        }
    }

    /// The box turned about the vertical axis so that its north side faces `wall`.
    fn turned_toward(self, wall: Face) -> Self {
        let [x0, y0, z0] = self.min;
        let [x1, y1, z1] = self.max;
        let (min, max) = match wall {
            Face::South => ([1.0 - x1, y0, 1.0 - z1], [1.0 - x0, y1, 1.0 - z0]),
            Face::West => ([z0, y0, x0], [z1, y1, x1]),
            Face::East => ([1.0 - z1, y0, 1.0 - x1], [1.0 - z0, y1, 1.0 - x0]),
            _ => (self.min, self.max),
        };
        Self { min, max }
    }
}

/// Where the aim stops on a block: one box, or all those of its shape.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum HitShape {
    Box(HitBox),
    Shape(Shape),
}

impl From<HitBox> for HitShape {
    fn from(hit_box: HitBox) -> Self {
        Self::Box(hit_box)
    }
}

impl HitShape {
    pub const FULL: Self = Self::Box(HitBox::FULL);

    pub fn is_full(self) -> bool {
        match self {
            Self::Box(hit_box) => hit_box == HitBox::FULL,
            Self::Shape(shape) => shape.is_full(),
        }
    }

    pub fn boxes(self) -> impl Iterator<Item = HitBox> {
        let (one, many) = match self {
            Self::Box(hit_box) => (Some(hit_box), Shape::Empty),
            Self::Shape(shape) => (None, shape),
        };
        one.into_iter().chain(many.boxes().iter().map(|cuboid| {
            let (min, max) = cuboid.bounds();
            HitBox { min, max }
        }))
    }
}

/// What holds a block up: the neighbour on `side` must be solid (or the same block when
/// `chains`, or the block `or`: a ladder's length on its foot), or, with `walls`, any
/// solid neighbour beside it (a rope tied to a wall).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Support {
    pub side: Face,
    pub chains: bool,
    pub walls: bool,
    pub or: Option<super::BlockId>,
}

impl Support {
    pub(super) const fn new(side: Face, chains: bool) -> Self {
        Self {
            side,
            chains,
            walls: false,
            or: None,
        }
    }

    pub(super) const fn or(self, block: super::BlockId) -> Self {
        Self {
            or: Some(block),
            ..self
        }
    }

    pub(super) const fn or_walls(self) -> Self {
        Self {
            walls: true,
            ..self
        }
    }
}

impl super::Block {
    /// Where the player's aim stops on this block: cubes (even without collision, like
    /// portals) and plants, not air or liquids.
    pub fn hit_box(&self) -> Option<HitShape> {
        match self.render {
            super::RenderKind::Cross => {
                let plane = self.attachment.map_or(HitBox::PLANT, HitBox::attached);
                Some(plane.into())
            }
            super::RenderKind::Invisible => None,
            _ if self.solid || self.fluid.is_none() => Some(match self.shape {
                Shape::Full => HitShape::FULL,
                shape => HitShape::Shape(shape),
            }),
            _ => None,
        }
    }
}
