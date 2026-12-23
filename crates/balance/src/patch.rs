//! A square of generated columns, and the tunnels dug through it.

use crate::survey::Survey;
use std::collections::BTreeSet;
use strata_core::content::{Block, BlockId, Registry};
use strata_core::coords::{ColumnPos, WORLD_HEIGHT};
use strata_worldgen::{Generator, WorldgenContent};

/// Columns and blocks along a side.
const COLUMNS: i32 = 3;
pub const SIDE: i32 = COLUMNS * 16;
/// Heights between two tunnels, and between the rows of tunnels of one height.
const TUNNEL_STEP: usize = 3;
const TUNNEL_ROWS: [i32; 3] = [8, 24, 40];
/// Rock left above a tunnel, for it to be one.
const ROOF: i32 = 4;

type Cell = (i32, i32, i32);

pub struct Patch {
    blocks: Vec<BlockId>,
    /// Height of the ground of each `[z * SIDE + x]`: trees, plants and water aside.
    tops: Vec<i32>,
}

/// What the measures tell apart, found once.
pub struct Kinds {
    /// Air and liquids, of any level.
    open: BTreeSet<BlockId>,
    /// Blocks the ground is made of, down from the surface.
    ground: BTreeSet<BlockId>,
}

impl Kinds {
    pub fn new(worldgen: &WorldgenContent, blocks: &Registry<BlockId, Block>) -> Self {
        let liquids = blocks.iter().filter(|(_, _, block)| block.fluid.is_some());
        let mut open: BTreeSet<BlockId> = liquids.map(|(id, _, _)| id).collect();
        open.insert(BlockId::AIR);
        let terrain = &worldgen.terrain;
        let mut ground: BTreeSet<BlockId> = [terrain.stone, terrain.deep_stone].into();
        for biome in worldgen.biomes() {
            ground.extend([biome.surface, biome.subsurface, biome.underwater]);
            ground.extend(biome.steep);
            ground.extend(biome.peaks.iter().map(|(_, block)| *block));
            ground.extend(biome.bands.iter().flat_map(|bands| bands.blocks.clone()));
        }
        Self { open, ground }
    }
}

fn index((x, y, z): Cell) -> Option<usize> {
    let inside = (0..SIDE).contains(&x) && (0..SIDE).contains(&z) && (0..WORLD_HEIGHT).contains(&y);
    inside.then_some(((y * SIDE + z) * SIDE + x) as usize)
}

impl Patch {
    pub fn generate(generator: &Generator, corner: ColumnPos, kinds: &Kinds) -> Self {
        let mut blocks = vec![BlockId::AIR; (SIDE * SIDE * WORLD_HEIGHT) as usize];
        for i in 0..COLUMNS * COLUMNS {
            let (cx, cz) = (i % COLUMNS, i / COLUMNS);
            let column = generator.generate(ColumnPos {
                x: corner.x + cx,
                z: corner.z + cz,
            });
            for y in 0..WORLD_HEIGHT {
                for (x, z) in (0..256).map(|n| (n % 16, n / 16)) {
                    if let Some(at) = index((cx * 16 + x, y, cz * 16 + z)) {
                        blocks[at] = column.get(x as u32, y, z as u32);
                    }
                }
            }
        }
        let mut patch = Self {
            blocks,
            tops: Vec::new(),
        };
        patch.tops = (0..SIDE * SIDE)
            .map(|n| patch.find_top(n % SIDE, n / SIDE, kinds))
            .collect();
        patch
    }

    fn find_top(&self, x: i32, z: i32, kinds: &Kinds) -> i32 {
        let ground = |y: &i32| kinds.ground.contains(&self.get((x, *y, z)));
        (0..WORLD_HEIGHT).rev().find(ground).unwrap_or(0)
    }

    fn get(&self, cell: Cell) -> BlockId {
        index(cell).map_or(BlockId::AIR, |at| self.blocks[at])
    }

    fn ground(&self, x: i32, z: i32) -> i32 {
        let top = self.tops.get((z * SIDE + x) as usize);
        top.copied().unwrap_or(0)
    }

    pub fn measure(&self, survey: &mut Survey, ores: &[BlockId], kinds: &Kinds) {
        survey.count_patch(self.ground(SIDE / 2, SIDE / 2));
        for block in self.blocks.iter().filter(|&&b| b != BlockId::AIR) {
            *survey.blocks.entry(*block).or_default() += 1;
        }
        self.caves(survey, ores, kinds);
        for y in (2..WORLD_HEIGHT).step_by(TUNNEL_STEP) {
            for z in TUNNEL_ROWS {
                self.tunnel(y, z, survey, ores);
            }
        }
    }

    /// Caves: every floor a player may stand on, and the veins showing in the open space.
    fn caves(&self, survey: &mut Survey, ores: &[BlockId], kinds: &Kinds) {
        let mut seen: BTreeSet<Cell> = BTreeSet::new();
        for (x, z) in (0..SIDE * SIDE).map(|n| (n % SIDE, n / SIDE)) {
            for y in 1..self.ground(x, z) - ROOF {
                let cell = (x, y, z);
                if self.is_floor(cell, kinds) {
                    survey.caves.entry(y).or_default().floor += 1;
                } else if ores.contains(&self.get(cell)) && self.is_open(cell) {
                    self.follow_vein(cell, &mut seen, ores);
                }
            }
        }
        for cell in seen {
            let layer = survey.caves.entry(cell.1).or_default();
            *layer.ores.entry(self.get(cell)).or_default() += 1;
        }
    }

    fn is_floor(&self, (x, y, z): Cell, kinds: &Kinds) -> bool {
        let air = |y| self.get((x, y, z)) == BlockId::AIR;
        air(y) && air(y + 1) && !kinds.open.contains(&self.get((x, y - 1, z)))
    }

    fn is_open(&self, (x, y, z): Cell) -> bool {
        let around = [
            (1, 0, 0),
            (-1, 0, 0),
            (0, 1, 0),
            (0, -1, 0),
            (0, 0, 1),
            (0, 0, -1),
        ];
        around.iter().any(|(dx, dy, dz)| {
            let next = (x + dx, y + dy, z + dz);
            index(next).is_some() && self.get(next) == BlockId::AIR
        })
    }

    /// Two blocks high, one wide, straight along x: what it breaks and the ores its walls,
    /// floor and ceiling show.
    fn tunnel(&self, y: i32, z: i32, survey: &mut Survey, ores: &[BlockId]) {
        let mut seen: BTreeSet<Cell> = BTreeSet::new();
        for x in (0..SIDE).filter(|&x| self.ground(x, z) > y + ROOF) {
            let layer = survey.layers.entry(y).or_default();
            layer.metres += 1;
            for cell in [(x, y, z), (x, y + 1, z)] {
                let block = self.get(cell);
                if block != BlockId::AIR && !ores.contains(&block) {
                    *layer.dug.entry(block).or_default() += 1;
                }
            }
            let shown = [
                (0, 0),
                (1, 0),
                (-1, 0),
                (2, 0),
                (0, 1),
                (1, 1),
                (0, -1),
                (1, -1),
            ];
            for (dy, dz) in shown {
                self.follow_vein((x, y + dy, z + dz), &mut seen, ores);
            }
        }
        for cell in seen {
            let layer = survey.layers.entry(y).or_default();
            *layer.ores.entry(self.get(cell)).or_default() += 1;
        }
    }

    /// Adds the vein of `start` to `seen`: every ore block touching it, corners included.
    fn follow_vein(&self, start: Cell, seen: &mut BTreeSet<Cell>, ores: &[BlockId]) {
        let mut open = vec![start];
        while let Some((x, y, z)) = open.pop() {
            if !ores.contains(&self.get((x, y, z))) || !seen.insert((x, y, z)) {
                continue;
            }
            for n in (0..27).filter(|&n| n != 13) {
                open.push((x + n % 3 - 1, y + n / 3 % 3 - 1, z + n / 9 - 1));
            }
        }
    }
}
