//! Finding a way over uneven ground: near, far around walls, and to a place shut in, which
//! costs every place allowed; then for a flyer, who has the most directions to look in.

use criterion::{Criterion, criterion_group, criterion_main};
use glam::DVec3;
use std::collections::HashMap;
use std::hint::black_box;
use std::path::Path;
use std::sync::Arc;
use strata_core::chunk::Column;
use strata_core::content::{Content, MobDef, Movement};
use strata_core::coords::{BlockPos, ColumnPos};
use strata_core::pack::PackSet;
use strata_core::path::{Goal, Limits, PathBlocks, Region, Walker, find};

/// Half-width of the ground, in columns.
const REACH: i32 = 4;
const LIMITS: Limits = Limits {
    places: 2000,
    distance: 48.0,
};

/// Stone up to y 64, one cell in five a block higher; walls across, each with one opening
/// at the other end; a closed room around (0, 32).
fn is_stone(x: i32, y: i32, z: i32) -> bool {
    let top = if (x * 7 + z * 3).rem_euclid(5) == 0 {
        65
    } else {
        64
    };
    let line = x.div_euclid(12);
    let across = x.rem_euclid(12) == 0 && x > 0 && z.abs() <= 12;
    let opening = if line % 2 == 0 { z > 9 } else { z < -9 };
    let room = x.abs().max((z - 32).abs()) == 3;
    y < top || (y < 70 && ((across && !opening) || room))
}

#[allow(clippy::expect_used)]
fn path(criterion: &mut Criterion) {
    let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../assets/packs");
    let packs = PackSet::discover(&dir, &mut Vec::new());
    let content = Content::load(&packs, &PackSet::default()).0;
    let stone = "strata:stone".parse().ok();
    let stone = stone.and_then(|id| content.blocks.key(&id)).expect("stone");
    let mut columns = HashMap::new();
    for pos in (-REACH..=REACH).flat_map(|x| (-REACH..=REACH).map(move |z| ColumnPos { x, z })) {
        let mut column = Column::empty(pos);
        for (x, z) in (0..16).flat_map(|x| (0..16).map(move |z| (x, z))) {
            for y in 40..72 {
                let at = BlockPos::new(pos.x * 16 + x as i32, y, pos.z * 16 + z as i32);
                if is_stone(at.x, at.y, at.z) {
                    column.set(x, y, z, stone);
                }
            }
        }
        columns.insert(pos, Arc::new(column));
    }
    let blocks = Arc::new(PathBlocks::new(&content));
    let start = DVec3::new(-5.5, 65.0, 0.5);
    let region = || {
        let column = |pos| columns.get(&pos).cloned();
        Region::around(start, 49.0, (Arc::clone(&blocks), 10_000), column)
    };
    let zombie = "strata:zombie".parse().ok();
    let zombie = zombie.and_then(|id| content.entities.by_identifier(&id));
    let zombie = zombie.expect("the game's own packs");
    let (def, stature) = (zombie.mob.expect("a creature"), zombie.stature());
    let stature = stature.expect("a creature");
    let bat = MobDef {
        movement: Movement::Air,
        fly: 5.0,
        ..def
    };
    let world = region();
    criterion.bench_function("path_region", |bencher| bencher.iter(region));
    let mut bench = |name: &str, def: &MobDef, at: [f64; 3]| {
        let walker = Walker::new(def, stature).expect("it moves");
        let goal = Goal::Reach {
            at: DVec3::from(at),
            within: 1.0,
        };
        let search = || find(&world, &walker, start, &goal, &LIMITS, || false);
        let route = search().expect("a way");
        println!("{name}: {} places, {:?}", route.searched, route.end);
        criterion.bench_function(name, |bencher| bencher.iter(|| black_box(search())));
    };
    bench("path_short", &def, [2.5, 65.0, 5.5]);
    bench("path_long", &def, [40.5, 65.0, 0.5]);
    bench("path_impossible", &def, [0.5, 65.0, 32.5]);
    bench("path_flying", &bat, [40.5, 66.0, 0.5]);
    bench("path_flying_impossible", &bat, [0.5, 20.0, 32.5]);
}

criterion_group!(benches, path);
criterion_main!(benches);
