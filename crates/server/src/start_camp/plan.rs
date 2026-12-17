//! Where the starting camp goes: the nearest spot to the spawn point, in rings, where
//! every cell of the layout stands on dry solid ground (no tree, no water, no lava, no
//! cave or ravine opening under it) at one height, give or take a block filled in.

use crate::rules::BlockRules;
use std::collections::HashMap;
use strata_core::camp::{CampCell, StartCamp};
use strata_core::chunk::Column;
use strata_core::content::BlockId;
use strata_core::coords::{BlockPos, ColumnPos, SECTION_SIZE, WORLD_HEIGHT};
use strata_worldgen::{Feature, Generator};

/// Air needed above the ground for the camp's blocks and the sleeper.
const HEADROOM: i32 = 3;
/// Caves may not open this many blocks under a cell.
const CAVE_MARGIN: i32 = 4;

/// The camp laid out on the terrain: every block to set, and where things are.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CampPlan {
    /// Ground filled in, plants cleared and the camp's blocks, in order.
    pub blocks: Vec<(BlockPos, BlockId)>,
    /// The cell the player's feet stand in on waking.
    pub wake: BlockPos,
    pub chest: Option<BlockPos>,
    pub tent: Option<BlockPos>,
    /// The place the scribbled map marks (the ground above a deposit).
    pub hint: Option<BlockPos>,
}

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
    columns: HashMap<ColumnPos, Column>,
    grounds: HashMap<(i32, i32), Option<Ground>>,
}

impl Terrain<'_> {
    fn block(&mut self, x: i32, y: i32, z: i32) -> BlockId {
        let pos = BlockPos::new(x, y, z);
        let generator = self.generator;
        let column = (self.columns)
            .entry(pos.column())
            .or_insert_with(|| generator.generate(pos.column()));
        let (lx, lz) = (x.rem_euclid(SECTION_SIZE), z.rem_euclid(SECTION_SIZE));
        column.get(lx as u32, y, lz as u32)
    }

    /// Clear air or a plant, never a liquid.
    fn clear(&mut self, x: i32, y: i32, z: i32) -> bool {
        let block = self.block(x, y, z);
        let rules = self.rules;
        rules.liquid(block).is_none() && (block == BlockId::AIR || rules.is_replaceable(block))
    }

    /// Dry solid ground with room above it, as the relief made it (no tree on top).
    fn ground(&mut self, x: i32, z: i32) -> Option<Ground> {
        if let Some(&known) = self.grounds.get(&(x, z)) {
            return known;
        }
        let found = self.find_ground(x, z);
        self.grounds.insert((x, z), found);
        found
    }

    fn find_ground(&mut self, x: i32, z: i32) -> Option<Ground> {
        let generator = self.generator;
        let y = (1..WORLD_HEIGHT - HEADROOM)
            .rev()
            .find(|&y| !self.clear(x, y, z))?;
        let block = self.block(x, y, z);
        let dry = y >= generator.content().terrain.sea_level
            && self.rules.is_solid(block)
            && self.rules.liquid(block).is_none();
        let relief = y == generator.surface_height(x, z);
        let room = (1..=HEADROOM).all(|up| self.clear(x, y + up, z));
        let sound = !generator.near_open_ravine(x, z)
            && !generator.tunnel_may_open(x, z, y - CAVE_MARGIN..=y);
        (dry && relief && room && sound).then_some(Ground { y, block })
    }
}

/// The camp near `spawn`, or `None` when no spot within its search radius will do.
pub fn plan(
    generator: &Generator,
    camp: &StartCamp,
    spawn: BlockPos,
    rules: &BlockRules,
) -> Option<CampPlan> {
    let mut terrain = Terrain {
        generator,
        rules,
        columns: HashMap::new(),
        grounds: HashMap::new(),
    };
    let (wx, wz) = camp.wake;
    rings(camp.search_radius)
        .map(|(dx, dz)| (spawn.x + dx - wx, spawn.z + dz - wz))
        .find_map(|origin| lay_out(&mut terrain, camp, origin))
        .map(|mut plan| {
            plan.hint = hint(generator, camp, plan.wake);
            plan
        })
}

/// The camp with its north-west corner at `origin`, if the ground there will do.
fn lay_out(terrain: &mut Terrain<'_>, camp: &StartCamp, origin: (i32, i32)) -> Option<CampPlan> {
    let at = |dx: i32, dz: i32| (origin.0 + dx, origin.1 + dz);
    let mut grounds = Vec::with_capacity(camp.cells.len());
    for &(dx, dz, cell) in &camp.cells {
        let (x, z) = at(dx, dz);
        grounds.push((x, z, cell, terrain.ground(x, z)?));
    }
    let level = grounds.iter().map(|(.., g)| g.y).max()?;
    if grounds.iter().any(|(.., g)| g.y < level - 1) {
        return None;
    }
    let (wx, wz) = at(camp.wake.0, camp.wake.1);
    let biome = &terrain.generator.sample(wx, wz).1.id;
    let mut blocks = Vec::new();
    for &(x, z, cell, ground) in &grounds {
        if ground.y < level {
            blocks.push((BlockPos::new(x, level, z), ground.block));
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
    let cell = |(dx, dz): (i32, i32)| {
        let (x, z) = at(dx, dz);
        BlockPos::new(x, level + 1, z)
    };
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

/// The ground above the nearest deposit of the hint's ores.
fn hint(generator: &Generator, camp: &StartCamp, from: BlockPos) -> Option<BlockPos> {
    let hint = camp.hint.as_ref()?;
    let r = hint.radius;
    let features = &generator.content().features;
    let veins = generator.deposits_near((from.x - r, from.z - r), (from.x + r, from.z + r));
    let distance = |pos: BlockPos| {
        let (dx, dz) = (i64::from(pos.x - from.x), i64::from(pos.z - from.z));
        dx * dx + dz * dz
    };
    let nearest = (veins.iter())
        .filter(|vein| match features.get(vein.feature) {
            Some(Feature::Deposit(deposit)) => hint.ores.contains(&deposit.ore),
            _ => false,
        })
        .map(|vein| vein.center)
        .filter(|&center| distance(center) <= i64::from(r) * i64::from(r))
        .min_by_key(|&center| (distance(center), center.x, center.z))?;
    let y = generator.surface_height(nearest.x, nearest.z) + 1;
    Some(BlockPos::new(nearest.x, y, nearest.z))
}
