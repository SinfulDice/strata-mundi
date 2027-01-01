//! One tick of 100 and 300 creatures walking on uneven ground: all of it, then with the
//! ways they find and follow, at rest, left to their minds (herds of cows, by day
//! and asleep; a farm fed from the ground; animals of the land with wolves among them), and the part of the physics alone.

use criterion::{Criterion, criterion_group, criterion_main};
use std::hint::black_box;
use std::path::Path;
use std::time::{Duration, Instant};
use strata_core::pack::PackSet;
use strata_server::mob_bench::Herd;

/// Ticks with a pause between them, as in play: the searches run on another thread, and the
/// caches of the processor are cold.
fn paced(rounds: u64, mut tick: impl FnMut() -> usize) -> Duration {
    (0..rounds)
        .map(|_| {
            std::thread::sleep(Duration::from_millis(2));
            let start = Instant::now();
            black_box(tick());
            start.elapsed()
        })
        .sum()
}

#[allow(clippy::expect_used)]
fn mobs(criterion: &mut Criterion) {
    let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../assets/packs");
    let packs = PackSet::discover(&dir, &mut Vec::new());
    for count in [0, 60] {
        let mut times: Vec<_> = (0..5).filter_map(|_| Herd::siege(&packs, count)).collect();
        times.sort();
        println!("columns with {count} creatures after someone out of reach: {times:?}");
    }
    let mut farm = Herd::farm(&packs, 100).expect("the game's own packs");
    farm.awaken();
    let mut ticks = 0;
    criterion.bench_function("mobs_100_farm", |bencher| {
        bencher.iter_custom(|rounds| {
            paced(rounds, || {
                ticks += 1;
                if ticks % 100 == 1 {
                    farm.feed();
                }
                farm.live()
            })
        });
    });
    let mut wild = Herd::wildlife(&packs, 100).expect("the game's own packs");
    wild.awaken();
    criterion.bench_function("mobs_100_wildlife", |bencher| {
        bencher.iter_custom(|rounds| paced(rounds, || wild.live()));
    });
    println!("{} animals on the farm after {ticks} ticks", farm.len());
    for name in [
        "zombie",
        "skeleton",
        "spider",
        "puffball",
        "cave_prowler",
        "giant_bat",
    ] {
        let species = format!("strata:{name}");
        let mut night = Herd::monsters(&packs, 40, &species).expect("the game's own packs");
        let mut ticks = 0;
        let mut hunt = move |night: &mut Herd| {
            ticks += 1;
            if ticks % 20 == 1 {
                night.alert();
            }
            night.live()
        };
        for _ in 0..200 {
            hunt(&mut night);
            std::thread::sleep(Duration::from_millis(2));
        }
        criterion.bench_function(&format!("mobs_40_{name}"), |bencher| {
            bencher.iter_custom(|rounds| paced(rounds, || hunt(&mut night)));
        });
        println!("{} of 40 left, {} informed", night.len(), night.informed());
    }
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
        criterion.bench_function(&format!("mobs_{count}_tick_paced"), |bencher| {
            bencher.iter_custom(|rounds| paced(rounds, || whole.tick()));
        });
        let mut afflicted = herd();
        afflicted.afflict();
        criterion.bench_function(&format!("mobs_{count}_effects"), |bencher| {
            bencher.iter(|| black_box(afflicted.tick()));
        });
        let mut going = herd();
        for _ in 0..200 {
            going.travel();
            std::thread::sleep(Duration::from_millis(2));
        }
        criterion.bench_function(&format!("mobs_{count}_paths"), |bencher| {
            bencher.iter_custom(|rounds| paced(rounds, || going.travel()));
        });
        println!("{} of {count} on their way", going.going());
        let mut resting = Herd::new(&packs, count).expect("the game's own packs");
        for _ in 0..200 {
            resting.rest();
        }
        criterion.bench_function(&format!("mobs_{count}_rest"), |bencher| {
            bencher.iter(|| black_box(resting.rest()));
        });
        let mut living = herd();
        living.awaken();
        for _ in 0..200 {
            living.live();
            std::thread::sleep(Duration::from_millis(2));
        }
        criterion.bench_function(&format!("mobs_{count}_minds"), |bencher| {
            bencher.iter_custom(|rounds| paced(rounds, || living.live()));
        });
        let (informed, left) = (living.informed(), living.len());
        println!("{informed} of {left} know of the player");
        let mut cows = Herd::cows(&packs, count).expect("the game's own packs");
        cows.awaken();
        for (name, night) in [("herd", false), ("herd_asleep", true)] {
            cows.set_night(night);
            for _ in 0..400 {
                cows.live();
                std::thread::sleep(Duration::from_millis(2));
            }
            criterion.bench_function(&format!("mobs_{count}_{name}"), |bencher| {
                bencher.iter_custom(|rounds| paced(rounds, || cows.live()));
            });
        }
        let mut moving = herd();
        criterion.bench_function(&format!("mobs_{count}_physics"), |bencher| {
            bencher.iter(|| moving.physics());
        });
    }
}

criterion_group!(benches, mobs);
criterion_main!(benches);
