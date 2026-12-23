use super::{SIDES, side_code, side_of};
use crate::content::Face;
use crate::coords::BlockPos;

/// Most cells a painting covers, each way.
pub const MAX_SIDE: u8 = 4;

/// `size` as a painting can have it.
pub(crate) fn painting_size((across, up): (u8, u8)) -> (u8, u8) {
    (across.clamp(1, MAX_SIDE), up.clamp(1, MAX_SIDE))
}

/// One cell of a painting hung on a wall.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PaintingPart {
    /// Cells it covers, across and up.
    pub size: (u8, u8),
    /// This one, from the bottom left as one looks at it.
    pub cell: (u8, u8),
    /// The side of the cell its wall is on.
    pub wall: Face,
}

impl PaintingPart {
    pub(super) fn from_code(size: (u8, u8), code: u8) -> Self {
        let index = code / SIDES;
        Self {
            size,
            cell: (index % size.0, index / size.0),
            wall: side_of(code),
        }
    }

    pub fn code(self) -> u8 {
        (self.cell.1 * self.size.0 + self.cell.0) * SIDES + side_code(self.wall)
    }

    /// Every cell of the painting whose this one is at `pos`.
    pub fn cells(self, pos: BlockPos) -> impl Iterator<Item = (BlockPos, Self)> {
        let (dx, dz) = right_of(self.wall);
        let (w, h) = self.size;
        (0..h)
            .flat_map(move |up| (0..w).map(move |across| (across, up)))
            .map(move |cell| {
                let across = i32::from(cell.0) - i32::from(self.cell.0);
                let up = i32::from(cell.1) - i32::from(self.cell.1);
                let at = BlockPos {
                    x: pos.x + dx * across,
                    y: pos.y + up,
                    z: pos.z + dz * across,
                };
                (at, Self { cell, ..self })
            })
    }

    /// Where the picture of this cell is, from the top left.
    pub(super) fn picture(self) -> usize {
        let row = self.size.1 - 1 - self.cell.1;
        usize::from(row) * usize::from(self.size.0) + usize::from(self.cell.0)
    }
}

/// The way to the right, looking at the wall on the side `wall`.
fn right_of(wall: Face) -> (i32, i32) {
    match wall {
        Face::North => (1, 0),
        Face::South => (-1, 0),
        Face::East => (0, 1),
        _ => (0, -1),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_state_finds_its_way_back() {
        for size in [(1, 1), (3, 2), (4, 3)] {
            for code in 0..size.0 * size.1 * SIDES {
                assert_eq!(PaintingPart::from_code(size, code).code(), code);
            }
        }
        let top_left = PaintingPart {
            size: (3, 2),
            cell: (0, 1),
            wall: Face::North,
        };
        assert_eq!(top_left.picture(), 0);
        let corner = top_left.cells(BlockPos { x: 0, y: 10, z: 0 }).last();
        let (at, _) = corner.unwrap();
        assert_eq!((at.x, at.y, at.z), (2, 10, 0), "top right");
    }
}
