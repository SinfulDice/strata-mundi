//! What the generator really puts in the ground: worlds of several seeds are generated in
//! patches spread far apart, their blocks counted and tunnels dug through them.

use crate::patch::{Kinds, Patch, SIDE};
use anyhow::anyhow;
use std::collections::BTreeMap;
use std::ops::Range;
use std::sync::Arc;
use strata_core::content::BlockId;
use strata_core::coords::ColumnPos;
use strata_worldgen::{Generator, Seed, WorldgenContent};

/// Where patches are generated. Enough of them for the rarest ore to vary little.
#[derive(Debug, Clone)]
pub struct Plan {
    pub seeds: Range<u64>,
    /// Patches along each side of the square looked at in each world.
    pub side: i32,
    /// Columns between two patches: far enough to cross several biomes.
    pub spacing: i32,
}

impl Default for Plan {
    fn default() -> Self {
        Self {
            seeds: 1..9,
            side: 6,
            spacing: 61,
        }
    }
}

impl Plan {
    fn patches(&self) -> Vec<(u64, ColumnPos)> {
        let half = self.side * self.spacing / 2;
        let at = |i: i32| i * self.spacing - half;
        (self.seeds.clone())
            .flat_map(|seed| (0..self.side * self.side).map(move |i| (seed, i)))
            .map(|(seed, i)| {
                let (x, z) = (at(i % self.side), at(i / self.side));
                (seed, ColumnPos { x, z })
            })
            .collect()
    }
}

/// What the tunnels of one height met, in blocks.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Layer {
    /// Length dug.
    pub metres: u64,
    /// Blocks of the tunnel to break, by block (what caves already opened is free).
    pub dug: BTreeMap<BlockId, u64>,
    /// Ores seen on the walls, with the whole of their vein.
    pub ores: BTreeMap<BlockId, u64>,
}

/// What the caves of one height show, in blocks.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Hollow {
    /// Floors to walk on, each one block square.
    pub floor: u64,
    /// Ores in the open, with the whole of their vein.
    pub ores: BTreeMap<BlockId, u64>,
}

#[derive(Debug, Clone, Default, PartialEq)]
pub struct Survey {
    /// Columns (16×16) generated.
    pub columns: u64,
    pub blocks: BTreeMap<BlockId, u64>,
    /// By height of the tunnel's floor.
    pub layers: BTreeMap<i32, Layer>,
    pub caves: BTreeMap<i32, Hollow>,
    /// Sum of the ground heights, one per patch.
    ground: i64,
    patches: i64,
}

impl Survey {
    /// The same whatever the number of threads: only sums are kept.
    pub fn run(
        worldgen: &Arc<WorldgenContent>,
        plan: &Plan,
        ores: &[BlockId],
        kinds: &Kinds,
    ) -> anyhow::Result<Self> {
        let patches = plan.patches();
        let threads = std::thread::available_parallelism().map_or(1, |n| n.get());
        let share = patches.len().div_ceil(threads).max(1);
        let mut total = Self::default();
        std::thread::scope(|scope| {
            let workers: Vec<_> = (patches.chunks(share))
                .map(|part| scope.spawn(move || Self::of(worldgen, part, ores, kinds)))
                .collect();
            for worker in workers {
                let part = worker.join();
                total.add(part.map_err(|_| anyhow!("a survey thread stopped: counts would lie"))?);
            }
            Ok(total)
        })
    }

    fn of(
        worldgen: &Arc<WorldgenContent>,
        patches: &[(u64, ColumnPos)],
        ores: &[BlockId],
        kinds: &Kinds,
    ) -> Self {
        let mut survey = Self::default();
        let mut generator: Option<Generator> = None;
        for &(seed, corner) in patches {
            let known = generator.take().filter(|g| g.seed() == Seed(seed));
            let current = known.unwrap_or_else(|| Generator::new(Seed(seed), Arc::clone(worldgen)));
            let patch = Patch::generate(&current, corner, kinds);
            patch.measure(&mut survey, ores, kinds);
            generator = Some(current);
        }
        survey
    }

    fn add(&mut self, other: Self) {
        self.columns += other.columns;
        self.ground += other.ground;
        self.patches += other.patches;
        merge(&mut self.blocks, other.blocks);
        for (y, layer) in other.caves {
            let own = self.caves.entry(y).or_default();
            own.floor += layer.floor;
            merge(&mut own.ores, layer.ores);
        }
        for (y, layer) in other.layers {
            let own = self.layers.entry(y).or_default();
            own.metres += layer.metres;
            merge(&mut own.dug, layer.dug);
            merge(&mut own.ores, layer.ores);
        }
    }

    pub(crate) fn count_patch(&mut self, ground: i32) {
        self.columns += (SIDE * SIDE) as u64 / 256;
        self.ground += i64::from(ground);
        self.patches += 1;
    }

    /// Average height of dry ground or sea bed.
    pub fn ground_height(&self) -> i32 {
        i32::try_from(self.ground / self.patches.max(1)).unwrap_or(0)
    }

    /// Blocks of this kind per column.
    pub fn density(&self, block: BlockId) -> f64 {
        let count = self.blocks.get(&block).copied().unwrap_or(0);
        count as f64 / self.columns.max(1) as f64
    }

    /// The caves of `heights`, together.
    pub fn caves_between(&self, heights: Range<i32>) -> Hollow {
        let mut all = Hollow::default();
        for layer in self.caves.range(heights).map(|(_, layer)| layer) {
            all.floor += layer.floor;
            merge(&mut all.ores, layer.ores.clone());
        }
        all
    }

    /// The tunnels whose floor lies in `heights`, together.
    pub fn tunnels_between(&self, heights: Range<i32>) -> Layer {
        let mut all = Layer::default();
        for layer in self.layers.range(heights).map(|(_, layer)| layer) {
            all.metres += layer.metres;
            merge(&mut all.dug, layer.dug.clone());
            merge(&mut all.ores, layer.ores.clone());
        }
        all
    }
}

fn merge(into: &mut BTreeMap<BlockId, u64>, other: BTreeMap<BlockId, u64>) {
    for (block, count) in other {
        *into.entry(block).or_default() += count;
    }
}
