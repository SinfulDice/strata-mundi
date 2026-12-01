use criterion::{BatchSize, Criterion, criterion_group, criterion_main};
use std::collections::HashMap;
use std::path::Path;
use std::sync::Arc;
use strata_core::content::{BlockId, Content};
use strata_core::coords::BlockPos;
use strata_core::pack::PackSet;
use strata_core::structure::{DEFAULT_RADIUS, StructureSettings, reach};
use strata_core::updates::{BlockAccess, BlockUpdates, FluidSettings, UpdateRules};

const GROUND: i32 = 64;

/// Stone below y = 64, air above, with edits.
struct Plane {
    blocks: HashMap<BlockPos, BlockId>,
    stone: BlockId,
}

impl BlockAccess for Plane {
    fn block(&self, pos: BlockPos) -> Option<BlockId> {
        let default = if pos.y < GROUND {
            self.stone
        } else {
            BlockId::AIR
        };
        Some(self.blocks.get(&pos).copied().unwrap_or(default))
    }

    fn set_block(&mut self, pos: BlockPos, block: BlockId) -> bool {
        self.blocks.insert(pos, block);
        true
    }
}

fn content() -> Content {
    let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../assets/packs");
    let packs = PackSet::discover(&dir, &mut Vec::new());
    Content::load(&packs, &PackSet::default()).0
}

fn block(content: &Content, name: &str) -> BlockId {
    let id = name.parse().ok();
    id.and_then(|id| content.blocks.key(&id))
        .unwrap_or(BlockId::AIR)
}

fn plane(content: &Content) -> Plane {
    Plane {
        blocks: HashMap::new(),
        stone: block(content, "strata:stone"),
    }
}

fn sim(rules: &Arc<UpdateRules>) -> BlockUpdates {
    let mut sim = BlockUpdates::new(Arc::clone(rules), FluidSettings::default());
    sim.set_structure_settings(StructureSettings::default());
    sim
}

/// A 15 × 15 room four blocks high under 10 blocks of stone (as generated).
fn wide_mine(content: &Content) -> Plane {
    let mut world = plane(content);
    for (x, z) in (0..15).flat_map(|x| (0..15).map(move |z| (x, z))) {
        for y in 50..54 {
            world.blocks.insert(BlockPos::new(x, y, z), BlockId::AIR);
        }
    }
    world
}

/// A plank house 9 × 9, 5 high, with a floor on posts and a flat roof.
fn house(content: &Content, rules: &Arc<UpdateRules>) -> (Plane, BlockUpdates) {
    let planks = block(content, "strata:oak_planks");
    let mut world = plane(content);
    let mut sim = sim(rules);
    let mut changes = Vec::new();
    for (x, z) in (0..9).flat_map(|x| (0..9).map(move |z| (x, z))) {
        let wall = x == 0 || z == 0 || x == 8 || z == 8;
        for y in GROUND..GROUND + 5 {
            if wall || y == GROUND + 4 {
                sim.set_block(&mut world, BlockPos::new(x, y, z), planks, &mut changes);
            }
        }
    }
    sim.tick(&mut world, &mut changes);
    (world, sim)
}

fn collapse(c: &mut Criterion) {
    let content = content();
    let rules = Arc::new(UpdateRules::new(&content));
    let mut group = c.benchmark_group("structure");
    group.sample_size(20);
    group.bench_function("break_in_stone", |b| {
        b.iter_batched(
            || (plane(&content), sim(&rules)),
            |(mut world, mut sim)| {
                let mut changes = Vec::new();
                sim.set_block(
                    &mut world,
                    BlockPos::new(0, 40, 0),
                    BlockId::AIR,
                    &mut changes,
                );
                sim.tick(&mut world, &mut changes);
                changes.len()
            },
            BatchSize::SmallInput,
        );
    });
    group.bench_function("wide_mine_caves_in", |b| {
        b.iter_batched(
            || (wide_mine(&content), sim(&rules)),
            |(mut world, mut sim)| {
                let mut changes = Vec::new();
                sim.set_block(
                    &mut world,
                    BlockPos::new(0, 54, 0),
                    BlockId::AIR,
                    &mut changes,
                );
                sim.tick(&mut world, &mut changes);
                changes.len()
            },
            BatchSize::LargeInput,
        );
    });
    group.bench_function("house_wall_broken", |b| {
        b.iter_batched(
            || house(&content, &rules),
            |(mut world, mut sim)| {
                let mut changes = Vec::new();
                let pos = BlockPos::new(4, GROUND + 1, 0);
                sim.set_block(&mut world, pos, BlockId::AIR, &mut changes);
                sim.tick(&mut world, &mut changes);
                changes.len()
            },
            BatchSize::LargeInput,
        );
    });
    let (world, _) = house(&content, &rules);
    let planks = block(&content, "strata:oak_planks");
    group.bench_function("preview_on_roof", |b| {
        b.iter(|| {
            reach(
                &world,
                rules.structure(),
                BlockPos::new(9, GROUND + 4, 4),
                planks,
                DEFAULT_RADIUS,
            )
        });
    });
    group.finish();
}

criterion_group!(benches, collapse);
criterion_main!(benches);
