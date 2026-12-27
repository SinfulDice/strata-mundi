//! Creatures appearing on the terrain of the game: a tick by night as it goes, the dearest
//! ones, and with everybody there already.

use criterion::{Criterion, criterion_group, criterion_main};
use std::path::Path;
use strata_core::pack::PackSet;
use strata_server::spawn_bench::Wilds;

/// Between two searches of a place for monsters, as the packs say.
const WAVE: u64 = 80;
const MINUTE: u32 = 1200;

/// How long monsters stand still at the longest in half a minute.
fn stillness(wilds: &mut Wilds) -> String {
    let all = wilds.stillness(MINUTE / 2);
    let at = |share: f32| all.get((all.len() as f32 * share) as usize).copied();
    let longest = all.last().copied();
    format!(
        "{} monsters, still for {:?} s (median), {:?} s (one in ten), {longest:?} s (longest)",
        all.len(),
        at(0.5),
        at(0.9)
    )
}

#[allow(clippy::expect_used)]
fn spawns(criterion: &mut Criterion) {
    let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../assets/packs");
    let packs = PackSet::discover(&dir, &mut Vec::new());
    for seed in [1, 7, 42] {
        let mut wilds = Wilds::new(&packs, seed, 8).expect("the game's own packs");
        println!("seed {seed}: {:?}", wilds.census());
        for night in [true, false] {
            wilds.set_night(night);
            if !night {
                (0..MINUTE / 2).for_each(|_| wilds.live());
                println!("by day {}", stillness(&mut wilds));
            }
            for minute in 1..=6 {
                (0..MINUTE).for_each(|_| wilds.live());
                println!("night {night}, minute {minute}: {:?}", wilds.census());
            }
            if night {
                println!("by night {}", stillness(&mut wilds));
            }
        }
    }
    let mut wilds = Wilds::new(&packs, 1, 8).expect("the game's own packs");
    wilds.set_night(true);
    let mut ticks = 0;
    criterion.bench_function("spawns_night_tick", |bencher| {
        bencher.iter(|| {
            ticks += 1;
            if ticks % (10 * WAVE) == 0 {
                wilds.clear();
            }
            wilds.appear(1);
        });
    });
    // From a tick with a search to the next one.
    wilds.clear();
    while wilds.census().monsters == 0 {
        wilds.appear(1);
    }
    criterion.bench_function("spawns_search", |bencher| {
        bencher.iter(|| {
            wilds.clear();
            wilds.appear(WAVE);
        });
    });
    for _ in 0..200 {
        wilds.appear(WAVE);
    }
    println!("all there: {:?}", wilds.census());
    criterion.bench_function("spawns_all_there_tick", |bencher| {
        bencher.iter(|| wilds.appear(1));
    });
}

criterion_group!(benches, spawns);
criterion_main!(benches);
