//! Structural integrity on generated terrain: a wide cave dug deep under it caves in the
//! same way whatever the budget of a tick.

use crate::loader::tests::loader;
use crate::loader::{Bounded, ColumnLoader, Viewer};
use std::path::Path;
use std::sync::Arc;
use strata_core::content::{BlockId, Content};
use strata_core::coords::{BlockPos, ColumnPos, DEFAULT_WORLD_BORDER};
use strata_core::pack::PackSet;
use strata_core::structure::StructureSettings;
use strata_core::updates::{BlockUpdates, FluidSettings, UpdateRules};

const ROOM: i32 = 15;

fn loaded_terrain() -> ColumnLoader {
    let mut loader = loader();
    let viewer = Viewer {
        x: 8.0,
        z: 8.0,
        yaw: 0.0,
        view_distance: 2,
    };
    let mut quiet = 0;
    for _ in 0..5000 {
        loader.update(&viewer);
        let came = loader.wait_generated(std::time::Duration::from_millis(20));
        quiet = if came { 0 } else { quiet + 1 };
        let centre = loader.column(ColumnPos { x: 0, z: 0 }).is_some();
        if centre && quiet >= 20 {
            return loader;
        }
    }
    panic!("terrain not generated");
}

fn surface(loader: &ColumnLoader, x: i32, z: i32) -> i32 {
    (0..512)
        .rev()
        .find(|&y| {
            loader
                .block(BlockPos::new(x, y, z))
                .is_some_and(|b| b != BlockId::AIR)
        })
        .unwrap_or(0)
}

/// The blocks changed once the cave's ceiling is broken at a corner (only the first to
/// fall, or all of them once everything `settled`), and the ticks it took.
fn cave_in(cells_per_tick: u32, settled: bool) -> (Vec<(BlockPos, BlockId)>, u32) {
    let mut loader = loaded_terrain();
    let top = (0..ROOM)
        .map(|x| surface(&loader, x, x))
        .min()
        .unwrap_or(100);
    let floor = top - 44;
    for (x, z) in (0..ROOM).flat_map(|x| (0..ROOM).map(move |z| (x, z))) {
        for y in floor..floor + 4 {
            loader.set_block(BlockPos::new(x, y, z), BlockId::AIR);
        }
    }
    let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../assets/packs");
    let packs = PackSet::discover(&dir, &mut Vec::new());
    let content = Content::load(&packs, &PackSet::default()).0;
    let still = FluidSettings {
        flow: false,
        ..FluidSettings::default()
    };
    let mut sim = BlockUpdates::new(Arc::new(UpdateRules::new(&content)), still);
    sim.set_structure_settings(StructureSettings {
        enabled: true,
        cells_per_tick,
        ..StructureSettings::default()
    });
    let mut world = Bounded {
        loader: &mut loader,
        border: DEFAULT_WORLD_BORDER,
    };
    let mut changes = Vec::new();
    sim.set_block(
        &mut world,
        BlockPos::new(0, floor + 4, 0),
        BlockId::AIR,
        &mut changes,
    );
    let broken = changes.len();
    let mut ticks = 0;
    let busy = |sim: &BlockUpdates, changes: &Vec<_>| match settled {
        true => sim.active() > 0,
        false => changes.len() == broken,
    };
    while busy(&sim, &changes) && ticks < 20_000 {
        sim.tick(&mut world, &mut changes);
        ticks += 1;
    }
    (changes.split_off(broken), ticks)
}

#[test]
fn a_wide_cave_under_generated_terrain_caves_in_alike_with_any_budget() {
    let (whole, quick) = cave_in(1_000_000, false);
    let (spread, slow) = cave_in(2_000, false);
    assert!(
        whole.iter().any(|(pos, _)| (pos.x, pos.z) == (7, 7)),
        "its middle falls"
    );
    assert!(slow > quick, "{slow} ticks against {quick}");
    assert_eq!(whole, spread, "the same cave-in over several ticks");
}

#[test]
fn a_stroke_under_generated_terrain_only_brings_down_its_surroundings() {
    let (changes, ticks) = cave_in(8_192, true);
    assert!(ticks < 20_000, "settles");
    let reach = i32::from(strata_core::structure::DEFAULT_RADIUS) + 1;
    let far = changes
        .iter()
        .filter(|(pos, _)| pos.x.abs() > reach || pos.z.abs() > reach)
        .count();
    assert_eq!(far, 0, "{} changes, {far} far away", changes.len());
}
