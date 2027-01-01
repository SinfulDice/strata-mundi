//! Joinery and furniture: thin boards, posts and legs, each drawn once for the north side
//! and turned toward the others.

use super::{Cuboid, UNIT};
use crate::content::{Axis, FRONTS, Face};

/// A shape made of boxes. A side is always one of `FRONTS` unless said otherwise.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Model {
    /// A board against any side of the cell: doors, trapdoors.
    Panel(Face),
    Carpet,
    /// A post, and rails toward each linked side (bits in the order of `FRONTS`).
    Fence(u8),
    /// A gate one passes toward `side`; open, its leaves swing to that side.
    Gate {
        side: Face,
        open: bool,
    },
    /// Rungs against a side.
    Ladder(Face),
    Chain(Axis),
    /// A board on a post, across (`false`) or along the north-south axis.
    SignPost(bool),
    /// A board hung on a side.
    SignBoard(Face),
    /// A cloth facing this side, on a pole.
    BannerPost(Face),
    /// A cloth hung on a side.
    BannerBoard(Face),
    /// A chair whose back is on this side.
    Chair(Face),
    /// A top, and a leg at each corner no linked side touches (bits as for fences).
    Table(u8),
    /// A plank and its brackets against a side.
    Shelf(Face),
    Pot,
    /// A head in the middle of the floor.
    Head,
    /// A head held by a side.
    WallHead(Face),
}

const LINKS: u8 = 16;
/// Where each kind starts among the models.
const CARPET: usize = 6;
const FENCES: usize = CARPET + 1;
const GATES: usize = FENCES + LINKS as usize;
const LADDERS: usize = GATES + 8;
const CHAINS: usize = LADDERS + 4;
const POSTS: usize = CHAINS + 3;
const BOARDS: usize = POSTS + 2;
const CHAIRS: usize = BOARDS + 4;
const TABLES: usize = CHAIRS + 4;
const SHELVES: usize = TABLES + LINKS as usize;
const POT: usize = SHELVES + 4;
const BANNER_POSTS: usize = POT + 1;
const BANNER_BOARDS: usize = BANNER_POSTS + 4;
const HEAD: usize = BANNER_BOARDS + 4;
const WALL_HEADS: usize = HEAD + 1;

impl Model {
    /// Every model, each at its `index`.
    pub(super) fn all() -> impl Iterator<Item = Self> {
        let gates = [false, true]
            .into_iter()
            .flat_map(|open| FRONTS.map(|side| Self::Gate { side, open }));
        (Face::ALL.into_iter().map(Self::Panel))
            .chain([Self::Carpet])
            .chain((0..LINKS).map(Self::Fence))
            .chain(gates)
            .chain(FRONTS.map(Self::Ladder))
            .chain(Axis::ALL.map(Self::Chain))
            .chain([false, true].map(Self::SignPost))
            .chain(FRONTS.map(Self::SignBoard))
            .chain(FRONTS.map(Self::Chair))
            .chain((0..LINKS).map(Self::Table))
            .chain(FRONTS.map(Self::Shelf))
            .chain([Self::Pot])
            .chain(FRONTS.map(Self::BannerPost))
            .chain(FRONTS.map(Self::BannerBoard))
            .chain([Self::Head])
            .chain(FRONTS.map(Self::WallHead))
    }

    pub(super) fn index(self) -> usize {
        match self {
            Self::Panel(face) => face.index(),
            Self::Carpet => CARPET,
            Self::Fence(links) => FENCES + usize::from(links % LINKS),
            Self::Gate { side, open } => GATES + 4 * usize::from(open) + front(side),
            Self::Ladder(side) => LADDERS + front(side),
            Self::Chain(axis) => CHAINS + axis as usize,
            Self::SignPost(turned) => POSTS + usize::from(turned),
            Self::SignBoard(side) => BOARDS + front(side),
            Self::Chair(side) => CHAIRS + front(side),
            Self::Table(links) => TABLES + usize::from(links % LINKS),
            Self::Shelf(side) => SHELVES + front(side),
            Self::Pot => POT,
            Self::BannerPost(side) => BANNER_POSTS + front(side),
            Self::BannerBoard(side) => BANNER_BOARDS + front(side),
            Self::Head => HEAD,
            Self::WallHead(side) => WALL_HEADS + front(side),
        }
    }

    /// Bodies cannot jump over it.
    pub(super) fn is_tall(self) -> bool {
        matches!(self, Self::Fence(_) | Self::Gate { open: false, .. })
    }

    pub(super) fn boxes(self) -> Vec<Cuboid> {
        match self {
            Self::Panel(Face::Down) => vec![cuboid([0, 0, 0], [16, 3, 16])],
            Self::Panel(Face::Up) => vec![cuboid([0, 13, 0], [16, 16, 16])],
            Self::Panel(side) => turned(side, &[([0, 0, 0], [16, 16, 3])]),
            Self::Carpet => vec![cuboid([0, 0, 0], [16, 1, 16])],
            Self::Fence(links) => fence(links),
            Self::Gate { side, open } => turned(side, if open { &GATE_OPEN } else { &GATE_SHUT }),
            Self::Ladder(side) => turned(side, &[([0, 0, 0], [16, 16, 1])]),
            Self::Chain(axis) => chain(axis),
            Self::SignPost(along) => {
                let side = if along { Face::East } else { Face::North };
                turned(side, &[([7, 0, 7], [9, 7, 9]), ([0, 7, 7], [16, 16, 9])])
            }
            Self::SignBoard(side) => turned(side, &[([0, 4, 0], [16, 13, 2])]),
            Self::BannerPost(side) => {
                turned(side, &[([7, 0, 7], [9, 16, 9]), ([1, 2, 6], [15, 16, 7])])
            }
            Self::BannerBoard(side) => turned(side, &[([1, 2, 0], [15, 16, 1])]),
            Self::Chair(side) => turned(side, &CHAIR),
            Self::Table(links) => table(links),
            Self::Shelf(side) => turned(
                side,
                &[
                    ([0, 5, 0], [16, 7, 8]),
                    ([2, 2, 0], [4, 5, 4]),
                    ([12, 2, 0], [14, 5, 4]),
                ],
            ),
            Self::Pot => vec![cuboid([5, 0, 5], [11, 6, 11])],
            Self::Head => vec![cuboid([4, 0, 4], [12, 8, 12])],
            Self::WallHead(side) => turned(side, &[([4, 4, 0], [12, 12, 8])]),
        }
    }
}

type Corners = ([u8; 3], [u8; 3]);

const GATE_SHUT: [Corners; 5] = [
    ([0, 5, 7], [2, 16, 9]),
    ([14, 5, 7], [16, 16, 9]),
    ([2, 6, 7], [14, 9, 9]),
    ([2, 12, 7], [14, 15, 9]),
    ([6, 9, 7], [10, 12, 9]),
];
const GATE_OPEN: [Corners; 8] = [
    ([0, 5, 7], [2, 16, 9]),
    ([14, 5, 7], [16, 16, 9]),
    ([0, 6, 1], [2, 9, 7]),
    ([0, 12, 1], [2, 15, 7]),
    ([0, 9, 1], [2, 12, 3]),
    ([14, 6, 1], [16, 9, 7]),
    ([14, 12, 1], [16, 15, 7]),
    ([14, 9, 1], [16, 12, 3]),
];
const CHAIR: [Corners; 7] = [
    ([2, 7, 2], [14, 9, 14]),
    ([2, 0, 2], [4, 7, 4]),
    ([12, 0, 2], [14, 7, 4]),
    ([2, 0, 12], [4, 7, 14]),
    ([12, 0, 12], [14, 7, 14]),
    ([2, 9, 2], [4, 16, 4]),
    ([4, 11, 2], [14, 16, 4]),
];

const fn cuboid(min: [u8; 3], max: [u8; 3]) -> Cuboid {
    Cuboid::new(min, max)
}

fn front(side: Face) -> usize {
    FRONTS.iter().position(|&f| f == side).unwrap_or(0)
}

/// The boxes of the north side, turned about the middle of the cell toward `side`.
fn turned(side: Face, boxes: &[Corners]) -> Vec<Cuboid> {
    let turn = |[x, y, z]: [u8; 3]| match side {
        Face::East => [UNIT - z, y, x],
        Face::South => [UNIT - x, y, UNIT - z],
        Face::West => [z, y, UNIT - x],
        _ => [x, y, z],
    };
    (boxes.iter())
        .map(|&(min, max)| {
            let (a, b) = (turn(min), turn(max));
            let corner = |pick: fn(u8, u8) -> u8| std::array::from_fn(|i| pick(a[i], b[i]));
            cuboid(corner(u8::min), corner(u8::max))
        })
        .collect()
}

fn linked(links: u8, side: Face) -> bool {
    links & (1 << front(side)) != 0
}

fn fence(links: u8) -> Vec<Cuboid> {
    let rails = [([7, 6, 0], [9, 9, 6]), ([7, 12, 0], [9, 15, 6])];
    let arms = (FRONTS.into_iter())
        .filter(|&side| linked(links, side))
        .flat_map(|side| turned(side, &rails));
    std::iter::once(cuboid([6, 0, 6], [10, 16, 10]))
        .chain(arms)
        .collect()
}

fn table(links: u8) -> Vec<Cuboid> {
    let corners = [
        (Face::North, Face::West, [1, 1]),
        (Face::North, Face::East, [13, 1]),
        (Face::South, Face::West, [1, 13]),
        (Face::South, Face::East, [13, 13]),
    ];
    let legs = (corners.into_iter())
        .filter(|&(a, b, _)| !linked(links, a) && !linked(links, b))
        .map(|(_, _, [x, z])| cuboid([x, 0, z], [x + 2, 13, z + 2]));
    std::iter::once(cuboid([0, 13, 0], [16, 16, 16]))
        .chain(legs)
        .collect()
}

/// Two crossed blades, so the links show from every side.
fn chain(axis: Axis) -> Vec<Cuboid> {
    let along = |[a, y, b]: [u8; 3]| match axis {
        Axis::X => [y, a, b],
        Axis::Y => [a, y, b],
        Axis::Z => [a, b, y],
    };
    [([6, 0, 7], [10, 16, 9]), ([7, 0, 6], [9, 16, 10])]
        .map(|(min, max)| cuboid(along(min), along(max)))
        .to_vec()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn each_model_has_its_own_index() {
        for (index, model) in Model::all().enumerate() {
            assert_eq!(model.index(), index, "{model:?}");
            for cuboid in model.boxes() {
                assert!(
                    (0..3).all(|i| cuboid.min[i] < cuboid.max[i] && cuboid.max[i] <= UNIT),
                    "{model:?}"
                );
            }
        }
    }

    #[test]
    fn a_side_turns_with_the_model() {
        let shelf = |side| Model::Shelf(side).boxes()[0];
        assert_eq!(shelf(Face::North), cuboid([0, 5, 0], [16, 7, 8]));
        assert_eq!(shelf(Face::South), cuboid([0, 5, 8], [16, 7, 16]));
        assert_eq!(shelf(Face::East), cuboid([8, 5, 0], [16, 7, 16]));
        assert_eq!(shelf(Face::West), cuboid([0, 5, 0], [8, 7, 16]));
    }

    #[test]
    fn tables_in_a_row_share_their_legs() {
        let legs = |links| Model::Table(links).boxes().len() - 1;
        assert_eq!(legs(0), 4);
        assert_eq!(legs(0b0100), 2, "a table to the east");
        assert_eq!(legs(0b1100), 0, "in the middle of a row");
    }
}
