//! Explosions, whatever sets them off: which blocks give way, and how hard bodies are hit.
//! The world is only read here; `Game::explode` carries it out.

use crate::coords::BlockPos;
use glam::DVec3;
use serde::Deserialize;
use std::cell::Cell;

/// Distance between two looks along the way to a block.
const STRIDE: f64 = 0.25;

/// How strong one is, as packs write it.
#[derive(Debug, Clone, Copy, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Blast {
    /// A block gives way when its distance and the hardness of all that stands on the way,
    /// itself included, add up to this at most; 0 breaks nothing.
    pub power: f64,
    /// Blocks from which nobody is hurt.
    pub reach: f64,
    /// To who stands right there; less and less farther.
    pub damage: f32,
    /// Share of the push of a player's full blow, right there.
    #[serde(default = "one")]
    pub push: f32,
}

fn one() -> f32 {
    1.0
}

/// What a blast meets in a cell.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Resists {
    /// It goes through, and leaves what is there.
    Nothing,
    Hardness(f64),
    /// It goes no farther.
    Everything,
}

impl Blast {
    pub const MAX_POWER: f64 = 12.0;

    pub fn is_right(&self) -> bool {
        (0.0..=Self::MAX_POWER).contains(&self.power)
            && (0.5..=32.0).contains(&self.reach)
            && (0.0..=1000.0).contains(&self.damage)
            && (0.0..=10.0).contains(&self.push)
    }

    /// The share of its harm and of its push left at `distance`.
    pub fn share(&self, distance: f64) -> f32 {
        (1.0 - distance / self.reach).clamp(0.0, 1.0) as f32
    }

    /// The blocks that give way around `centre`, the nearest first.
    pub fn crater(&self, centre: DVec3, resists: impl Fn(BlockPos) -> Resists) -> Vec<BlockPos> {
        if !centre.is_finite() {
            return Vec::new();
        }
        let radius = self.power.clamp(0.0, Self::MAX_POWER);
        let (least, most) = (cell_of(centre - radius), cell_of(centre + radius));
        let resists = Seen::new((least, most), resists);
        let mut broken = Vec::new();
        for x in least.x..=most.x {
            for y in least.y..=most.y {
                for z in least.z..=most.z {
                    let pos = BlockPos::new(x, y, z);
                    let away = middle(pos).distance(centre);
                    if away <= radius && self.breaks(centre, pos, &resists) {
                        broken.push((away, pos));
                    }
                }
            }
        }
        broken.sort_by(|(a, _), (b, _)| a.total_cmp(b));
        broken.into_iter().map(|(_, pos)| pos).collect()
    }

    fn breaks(
        &self,
        centre: DVec3,
        target: BlockPos,
        resists: &Seen<impl Fn(BlockPos) -> Resists>,
    ) -> bool {
        let Resists::Hardness(own) = resists.at(target) else {
            return false;
        };
        let way = middle(target) - centre;
        let mut left = self.power - way.length() - own;
        if left < 0.0 {
            return false;
        }
        let strides = (way.length() / STRIDE).ceil().max(1.0);
        let mut last = target;
        for stride in 0..strides as u32 {
            let cell = cell_of(centre + way * (f64::from(stride) / strides));
            if cell == last || cell == target {
                continue;
            }
            last = cell;
            match resists.at(cell) {
                Resists::Nothing => {}
                Resists::Hardness(hardness) => left -= hardness,
                Resists::Everything => return false,
            }
            if left < 0.0 {
                return false;
            }
        }
        left >= 0.0
    }
}

/// What each cell between two corners resists, asked once: the ways to all the blocks go
/// through the same ones.
struct Seen<F> {
    least: BlockPos,
    size: [usize; 3],
    cells: Vec<Cell<Option<Resists>>>,
    ask: F,
}

impl<F: Fn(BlockPos) -> Resists> Seen<F> {
    fn new((least, most): (BlockPos, BlockPos), ask: F) -> Self {
        let side = |least: i32, most: i32| (most - least + 1).max(0) as usize;
        let size = [
            side(least.x, most.x),
            side(least.y, most.y),
            side(least.z, most.z),
        ];
        Self {
            least,
            size,
            cells: vec![Cell::new(None); size.iter().product()],
            ask,
        }
    }

    fn at(&self, pos: BlockPos) -> Resists {
        let [x, y, z] = [
            pos.x - self.least.x,
            pos.y - self.least.y,
            pos.z - self.least.z,
        ]
        .map(|aside| aside as usize);
        let index = (x * self.size[1] + y) * self.size[2] + z;
        let Some(cell) = self.cells.get(index) else {
            return (self.ask)(pos);
        };
        let known = cell.get().unwrap_or_else(|| (self.ask)(pos));
        cell.set(Some(known));
        known
    }
}

fn middle(pos: BlockPos) -> DVec3 {
    DVec3::new(f64::from(pos.x), f64::from(pos.y), f64::from(pos.z)) + 0.5
}

fn cell_of(at: DVec3) -> BlockPos {
    let cell = at.floor().as_ivec3();
    BlockPos::new(cell.x, cell.y, cell.z)
}

#[cfg(test)]
mod tests {
    use super::*;

    const BLAST: Blast = Blast {
        power: 3.0,
        reach: 5.0,
        damage: 10.0,
        push: 1.0,
    };
    const CENTRE: DVec3 = DVec3::new(0.5, 0.5, 0.5);

    /// Ground of `hardness` under y = 0.
    fn ground(hardness: f64) -> impl Fn(BlockPos) -> Resists {
        move |pos| match pos.y < 0 {
            true => Resists::Hardness(hardness),
            false => Resists::Nothing,
        }
    }

    #[test]
    fn the_harder_the_ground_the_smaller_the_crater() {
        let sizes =
            [0.2, 0.5, 1.5, 2.0, 50.0].map(|hardness| BLAST.crater(CENTRE, ground(hardness)).len());
        assert!(sizes.windows(2).all(|pair| pair[0] >= pair[1]), "{sizes:?}");
        assert!(sizes[0] > sizes[2] && sizes[2] > 0, "{sizes:?}");
        assert_eq!(sizes[4], 0);
        let none = Blast {
            power: 0.0,
            ..BLAST
        };
        assert!(none.crater(CENTRE, ground(0.0)).is_empty());
    }

    #[test]
    fn what_holds_shields_what_is_behind() {
        let row = |held: bool| {
            BLAST.crater(CENTRE, move |pos| match (pos.x, pos.y, pos.z) {
                (1, 0, 0) if held => Resists::Everything,
                (1 | 2, 0, 0) => Resists::Hardness(0.3),
                _ => Resists::Nothing,
            })
        };
        assert_eq!(row(false), [BlockPos::new(1, 0, 0), BlockPos::new(2, 0, 0)]);
        assert!(row(true).is_empty());
    }

    #[test]
    fn harm_fades_with_the_distance() {
        assert_eq!(
            [0.0, 2.5, 5.0, 9.0].map(|d| BLAST.share(d)),
            [1.0, 0.5, 0.0, 0.0]
        );
    }
}
