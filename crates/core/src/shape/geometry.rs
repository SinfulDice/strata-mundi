//! What drawing and culling need of a shape, measured from its boxes on the grid their
//! sides draw: inner faces vanish, neighbouring ones merge.

use super::{Cuboid, UNIT};
use crate::content::Face;

/// A visible rectangle of a shape, in sixteenths.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct FaceRect {
    pub face: Face,
    /// Position of its plane along the face's axis.
    pub depth: u8,
    /// `[a0, b0, a1, b1]` in the plane: x and z for up and down, x and y for north and
    /// south, z and y for east and west.
    pub rect: [u8; 4],
}

impl FaceRect {
    /// On the side of the cell, where a neighbour may hide it.
    pub fn on_border(&self) -> bool {
        self.depth == if positive(self.face) { UNIT } else { 0 }
    }

    pub fn is_whole(&self) -> bool {
        self.rect == [0, 0, UNIT, UNIT]
    }
}

/// A segment of the outline, in sixteenths.
pub type Edge = [[u8; 3]; 2];

#[derive(Debug, Clone)]
pub(super) struct Geometry {
    pub boxes: Vec<Cuboid>,
    pub faces: Vec<FaceRect>,
    pub edges: Vec<Edge>,
    pub covered: u8,
    /// What each side of the cell is covered by: one bit per sixteenth, by row.
    pub cover: [[u16; 16]; 6],
}

fn positive(face: Face) -> bool {
    matches!(face, Face::Up | Face::South | Face::East)
}

/// The axis across a face, and the two along it (`a`, `b`).
fn axes(face: Face) -> (usize, usize, usize) {
    match face {
        Face::Up | Face::Down => (1, 0, 2),
        Face::North | Face::South => (2, 0, 1),
        Face::East | Face::West => (0, 2, 1),
    }
}

/// The cells the sides of the boxes cut, filled or not.
struct Grid {
    cuts: [Vec<u8>; 3],
    filled: Vec<bool>,
}

impl Grid {
    fn of(boxes: &[Cuboid]) -> Self {
        let cuts = [0, 1, 2].map(|axis| {
            let mut cuts: Vec<u8> = (boxes.iter())
                .flat_map(|b| [b.min[axis], b.max[axis]])
                .chain([0, UNIT])
                .collect();
            cuts.sort_unstable();
            cuts.dedup();
            cuts
        });
        let mut grid = Self {
            cuts,
            filled: Vec::new(),
        };
        let [nx, ny, nz] = [0, 1, 2].map(|axis| grid.len(axis));
        for x in 0..nx {
            for y in 0..ny {
                for z in 0..nz {
                    let low = [grid.cuts[0][x], grid.cuts[1][y], grid.cuts[2][z]];
                    let inside =
                        |b: &Cuboid| (0..3).all(|i| (b.min[i]..b.max[i]).contains(&low[i]));
                    let filled = boxes.iter().any(inside);
                    grid.filled.push(filled);
                }
            }
        }
        grid
    }

    fn len(&self, axis: usize) -> usize {
        self.cuts[axis].len() - 1
    }

    /// Outside the cell counts as empty.
    fn get(&self, p: [isize; 3]) -> bool {
        let inside = (0..3).all(|i| (0..self.len(i) as isize).contains(&p[i]));
        inside && {
            let [x, y, z] = p.map(|c| c as usize);
            self.filled[(x * self.len(1) + y) * self.len(2) + z]
        }
    }

    fn faces(&self, face: Face, out: &mut Vec<FaceRect>) {
        let (n, a, b) = axes(face);
        let (step, side) = if positive(face) { (1, 1) } else { (-1, 0) };
        for layer in 0..self.len(n) {
            let visible = |i: usize, j: usize| {
                let mut p = [0; 3];
                (p[n], p[a], p[b]) = (layer as isize, i as isize, j as isize);
                let mut front = p;
                front[n] += step;
                self.get(p) && !self.get(front)
            };
            let (width, height) = (self.len(a), self.len(b));
            let mut open: Vec<Vec<bool>> = (0..height)
                .map(|j| (0..width).map(|i| visible(i, j)).collect())
                .collect();
            for j in 0..height {
                for i in 0..width {
                    if !open[j][i] {
                        continue;
                    }
                    let right = (i..width).take_while(|&k| open[j][k]).count();
                    let down = (j..height)
                        .take_while(|&k| open[k][i..i + right].iter().all(|&o| o))
                        .count();
                    for row in &mut open[j..j + down] {
                        row[i..i + right].fill(false);
                    }
                    out.push(FaceRect {
                        face,
                        depth: self.cuts[n][layer + side],
                        rect: [
                            self.cuts[a][i],
                            self.cuts[b][j],
                            self.cuts[a][i + right],
                            self.cuts[b][j + down],
                        ],
                    });
                }
            }
        }
    }

    /// Edges along `axis`: where the four cells around are not all alike two by two.
    fn edges(&self, axis: usize, out: &mut Vec<Edge>) {
        let (a, b) = ((axis + 1) % 3, (axis + 2) % 3);
        for i in 0..=self.len(a) {
            for j in 0..=self.len(b) {
                let mut start = None;
                for k in 0..=self.len(axis) {
                    let around = [(-1, -1), (0, -1), (-1, 0), (0, 0)].map(|(da, db)| {
                        let mut p = [0; 3];
                        p[axis] = k as isize;
                        p[a] = i as isize + da;
                        p[b] = j as isize + db;
                        self.get(p)
                    });
                    let sharp = !(around[0] == around[1] && around[2] == around[3]
                        || around[0] == around[2] && around[1] == around[3]);
                    match (sharp, start) {
                        (true, None) => start = Some(k),
                        (false, Some(from)) => {
                            let mut ends = [[0; 3]; 2];
                            for (end, at) in ends.iter_mut().zip([from, k]) {
                                end[axis] = self.cuts[axis][at];
                                end[a] = self.cuts[a][i];
                                end[b] = self.cuts[b][j];
                            }
                            out.push(ends);
                            start = None;
                        }
                        _ => {}
                    }
                }
            }
        }
    }
}

impl Geometry {
    pub fn of(boxes: Vec<Cuboid>) -> Self {
        let grid = Grid::of(&boxes);
        let mut faces = Vec::new();
        Face::ALL
            .iter()
            .for_each(|&face| grid.faces(face, &mut faces));
        let mut edges = Vec::new();
        (0..3).for_each(|axis| grid.edges(axis, &mut edges));
        let mut cover = [[0u16; 16]; 6];
        for face in faces.iter().filter(|face| face.on_border()) {
            let [a0, b0, a1, b1] = face.rect;
            for row in &mut cover[face.face.index()][usize::from(b0)..usize::from(b1)] {
                *row |= super::row_bits(a0, a1);
            }
        }
        let covered = (cover.iter().enumerate())
            .filter(|(_, rows)| rows.iter().all(|&row| row == u16::MAX))
            .fold(0, |bits, (face, _)| bits | (1 << face));
        Self {
            boxes,
            faces,
            edges,
            covered,
            cover,
        }
    }
}
