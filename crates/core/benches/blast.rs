use criterion::{Criterion, criterion_group, criterion_main};
use glam::DVec3;
use std::collections::HashMap;
use std::hint::black_box;
use strata_core::blast::{Blast, Resists};
use strata_core::coords::BlockPos;

/// Soft ground under y = 0, read as a world would be: through a map.
fn blasts(criterion: &mut Criterion) {
    let side = -14..14;
    let ground: HashMap<BlockPos, f64> = (side.clone())
        .flat_map(|x| {
            side.clone()
                .flat_map(move |y| (-14..14).map(move |z| (x, y, z)))
        })
        .filter(|&(_, y, _)| y < 0)
        .map(|(x, y, z)| (BlockPos::new(x, y, z), 0.5))
        .collect();
    let resists = |pos: BlockPos| match ground.get(&pos) {
        Some(&hardness) => Resists::Hardness(hardness),
        None => Resists::Nothing,
    };
    for power in [3.0, 12.0] {
        let blast = Blast {
            power,
            reach: 5.0,
            damage: 16.0,
            push: 1.0,
        };
        criterion.bench_function(&format!("blast_crater_{power}"), |bencher| {
            bencher.iter(|| blast.crater(black_box(DVec3::new(0.5, 0.5, 0.5)), resists));
        });
    }
}

criterion_group!(benches, blasts);
criterion_main!(benches);
