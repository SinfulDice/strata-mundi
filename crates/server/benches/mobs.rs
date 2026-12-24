//! One tick of 100 and 300 creatures walking on uneven ground: all of it, then the part
//! of the physics alone.

use criterion::{Criterion, criterion_group, criterion_main};
use std::hint::black_box;
use std::path::Path;
use strata_core::pack::PackSet;
use strata_server::mob_bench::Herd;

#[allow(clippy::expect_used)]
fn mobs(criterion: &mut Criterion) {
    let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../assets/packs");
    let packs = PackSet::discover(&dir, &mut Vec::new());
    for count in [100, 300] {
        let herd = || {
            let mut herd = Herd::new(&packs, count).expect("the game's own packs");
            for _ in 0..40 {
                herd.tick();
            }
            assert_eq!(herd.len(), count, "none may die");
            herd
        };
        let mut whole = herd();
        criterion.bench_function(&format!("mobs_{count}_tick"), |bencher| {
            bencher.iter(|| black_box(whole.tick()));
        });
        let mut moving = herd();
        criterion.bench_function(&format!("mobs_{count}_physics"), |bencher| {
            bencher.iter(|| moving.physics());
        });
    }
}

criterion_group!(benches, mobs);
criterion_main!(benches);
