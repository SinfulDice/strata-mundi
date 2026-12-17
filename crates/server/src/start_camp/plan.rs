//! Where the starting camp goes: the nearest spot to the spawn point, in rings, where
//! every cell of the layout stands on dry solid ground of the relief (no trunk, no
//! water, no lava, no cave or ravine opening under it). Leaves above are cut. Ground
//! within a block of the highest is filled in; when no such spot exists, the one with
//! the smallest step is levelled, up to `MAX_STEP`.

use crate::rules::BlockRules;
use std::collections::{HashMap, HashSet};
use strata_core::camp::{CampCell, StartCamp};
use strata_core::chunk::Column;
use strata_core::content::BlockId;
use strata_core::coords::{BlockPos, ColumnPos, SECTION_SIZE};
use strata_worldgen::{Feature, Generator};

/// Air needed above the ground for the camp's blocks and the sleeper.
const HEADROOM: i32 = 3;
/// Caves may not open this many blocks under a cell.
const CAVE_MARGIN: i32 = 4;
/// Highest step between cells levelled when no flatter spot exists.
const MAX_STEP: i32 = 4;

/// The camp laid out on the terrain: every block to set, and where things are.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CampPlan {
    /// Ground filled in, plants and leaves cleared and the camp's blocks, in order.
    pub blocks: Vec<(BlockPos, BlockId)>,
    /// The cell the player's feet stand in on waking.
    pub wake: BlockPos,
    pub chest: Option<BlockPos>,
    pub tent: Option<BlockPos>,
    /// The place the scribbled map marks (the ground above a deposit).
    pub hint: Option<BlockPos>,
}

/// The columns generated while searching, reused to build the camp.
pub type Generated = HashMap<ColumnPos, Column>;

/// The top of the ground at a column: its height and block.
#[derive(Debug, Clone, Copy)]
struct Ground {
    y: i32,
    block: BlockId,
}

/// Generated columns and the ground found in them, kept while searching.
struct Terrain<'a> {
    generator: &'a Generator,
    rules: &'a BlockRules,
    /// Leaves and vines of the trees: cut away above the camp.
    cuttable: HashSet<BlockId>,
    columns: Generated,
    grounds: HashMap<(i32, i32), Option<Ground>>,
}

impl<'a> Terrain<'a> {
    fn new(generator: &'a Generator, rules: &'a BlockRules) -> Self {
        let trees = generator.content().features.iter();
        let cuttable = trees
            .filter_map(|feature| match feature {
                Feature::Tree(tree) => Some([Some(tree.leaves), tree.vines]),
                _ => None,
            })
            .flatten()
            .flatten()
            .collect();
        Self {
            generator,
            rules,
            cuttable,
            columns: HashMap::new(),
            grounds: HashMap::new(),
        }
    }

    fn block(&mut self, x: i32, y: i32, z: i32) -> BlockId {
        let pos = BlockPos::new(x, y, z);
        let generator = self.generator;
        let column = (self.columns)
            .entry(pos.column())
            .or_insert_with(|| generator.generate(pos.column()));
        let (lx, lz) = (x.rem_euclid(SECTION_SIZE), z.rem_euclid(SECTION_SIZE));
        column.get(lx as u32, y, lz as u32)
    }

    /// Air, a plant or leaves: cleared for the camp. Never a liquid or a trunk.
    fn clearable(&mut self, x: i32, y: i32, z: i32) -> bool {
        let block = self.block(x, y, z);
        let rules = self.rules;
        rules.liquid(block).is_none()
            && (block == BlockId::AIR
                || rules.is_replaceable(block)
                || self.cuttable.contains(&block))
    }

    fn ground(&mut self, x: i32, z: i32) -> Option<Ground> {
        if let Some(&known) = self.grounds.get(&(x, z)) {
            return known;
        }
        let found = self.find_ground(x, z);
        self.grounds.insert((x, z), found);
        found
    }

    /// Dry solid ground of the relief, with room above it once leaves are cut.
    fn find_ground(&mut self, x: i32, z: i32) -> Option<Ground> {
        let generator = self.generator;
        let y = generator.surface_height(x, z);
        let block = self.block(x, y, z);
        let dry = y >= generator.content().terrain.sea_level
            && self.rules.is_solid(block)
            && self.rules.liquid(block).is_none()
            && !self.cuttable.contains(&block);
        let room = (1..=HEADROOM).all(|up| self.clearable(x, y + up, z));
        let sound = !generator.near_open_ravine(x, z)
            && !generator.tunnel_may_open(x, z, y - CAVE_MARGIN..=y);
        (dry && room && sound).then_some(Ground { y, block })
    }
}

/// The camp near `spawn` and the columns generated for it, or `None` when no spot
/// within its search radius will do.
pub fn plan(
    generator: &Generator,
    camp: &StartCamp,
    spawn: BlockPos,
    rules: &BlockRules,
) -> Option<(CampPlan, Generated)> {
    let mut terrain = Terrain::new(generator, rules);
    let (wx, wz) = camp.wake;
    let mut best: Option<(i32, (i32, i32))> = None;
    for (dx, dz) in rings(camp.search_radius) {
        let origin = (spawn.x + dx - wx, spawn.z + dz - wz);
        let Some(step) = step(&mut terrain, camp, origin) else {
            continue;
        };
        if best.is_none_or(|(least, _)| step < least) {
            best = Some((step, origin));
        }
        if step <= 1 {
            break;
        }
    }
    let (_, origin) = best.filter(|&(step, _)| step <= MAX_STEP)?;
    let mut plan = lay_out(&mut terrain, camp, origin)?;
    plan.hint = super::hint::hint(generator, camp, plan.wake);
    Some((plan, terrain.columns))
}

/// The cells at `origin` with their ground, if every one has some.
fn grounds(
    terrain: &mut Terrain<'_>,
    camp: &StartCamp,
    origin: (i32, i32),
) -> Option<Vec<(i32, i32, CampCell, Ground)>> {
    (camp.cells.iter())
        .map(|&(dx, dz, cell)| {
            let (x, z) = (origin.0 + dx, origin.1 + dz);
            Some((x, z, cell, terrain.ground(x, z)?))
        })
        .collect()
}

/// The difference between the highest and the lowest ground under the camp.
fn step(terrain: &mut Terrain<'_>, camp: &StartCamp, origin: (i32, i32)) -> Option<i32> {
    let grounds = grounds(terrain, camp, origin)?;
    let heights = grounds.iter().map(|(.., g)| g.y);
    Some(heights.clone().max()? - heights.min()?)
}

/// The camp with its north-west corner at `origin`, ground levelled to the highest.
fn lay_out(terrain: &mut Terrain<'_>, camp: &StartCamp, origin: (i32, i32)) -> Option<CampPlan> {
    let grounds = grounds(terrain, camp, origin)?;
    let level = grounds.iter().map(|(.., g)| g.y).max()?;
    let (wx, wz) = (origin.0 + camp.wake.0, origin.1 + camp.wake.1);
    let biome = &terrain.generator.sample(wx, wz).1.id;
    let mut blocks = Vec::new();
    for &(x, z, cell, ground) in &grounds {
        for y in ground.y + 1..=level {
            blocks.push((BlockPos::new(x, y, z), ground.block));
        }
        for up in 1..=HEADROOM {
            if terrain.block(x, level + up, z) != BlockId::AIR {
                blocks.push((BlockPos::new(x, level + up, z), BlockId::AIR));
            }
        }
        if let CampCell::Block(ch) = cell {
            blocks.push((BlockPos::new(x, level + 1, z), camp.block(ch, biome)?));
        }
    }
    let cell = |(dx, dz): (i32, i32)| BlockPos::new(origin.0 + dx, level + 1, origin.1 + dz);
    Some(CampPlan {
        blocks,
        wake: cell(camp.wake),
        chest: camp.chest.map(cell),
        tent: camp.tent.map(cell),
        hint: None,
    })
}

/// Offsets on growing square rings around the centre, up to `radius`.
fn rings(radius: i32) -> impl Iterator<Item = (i32, i32)> {
    std::iter::once((0, 0)).chain((1..=radius.max(0)).flat_map(|r| {
        (-r..=r).flat_map(move |i| {
            let sides = [(i, -r), (i, r)];
            let ends = (i > -r && i < r).then_some([(-r, i), (r, i)]);
            sides.into_iter().chain(ends.into_iter().flatten())
        })
    }))
}
