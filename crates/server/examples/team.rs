//! What companions bring to a player who defends themselves all night, and what they cost
//! (`docs/regles/equilibrage.md`): `cargo run --release -p strata-server --example team
//! [worlds] [armour] [gear] [danger]`. Every team plays the same worlds; `armour` at 1 gives iron
//! plates; `gear` dresses the companions, in iron at 1, in diamond at 2;
//! `danger`: the world option, in percent.
//! As for `nights`, this compares teams, it does not tell how the game feels.

use std::path::Path;
use std::sync::atomic::{AtomicU64, Ordering};
use strata_core::content::Content;
use strata_core::pack::PackSet;
use strata_server::spawn_bench::{Gear, Lodging, Outcome, Scene, Wilds};

const VIEW: u32 = 7;
/// Worlds played at once.
const THREADS: usize = 3;
/// Those of the measure of the cost, and its ticks.
const COSTS: (u64, u32) = (4, 1200);

const TEAMS: [(&str, &[&str]); 5] = [
    ("seul", &[]),
    (
        "trois attaquants",
        &["strata:wolf", "strata:dog", "strata:wildcat"],
    ),
    (
        "attaquant, soigneur, protecteur",
        &["strata:wolf", "strata:parrot", "strata:giant_tortoise"],
    ),
    ("un attaquant", &["strata:wolf"]),
    (
        "soigneur, protecteur",
        &["strata:parrot", "strata:giant_tortoise"],
    ),
];

fn play(packs: &PackSet, content: &Content, scene: Scene, worlds: u64) -> Vec<Outcome> {
    let next = AtomicU64::new(1);
    let work = || {
        let mut done = Vec::new();
        loop {
            let seed = next.fetch_add(1, Ordering::Relaxed);
            if seed > worlds {
                return done;
            }
            if let Some(mut wilds) = Wilds::of(packs, content, seed, VIEW) {
                done.push(wilds.night(content, scene));
            }
        }
    };
    std::thread::scope(|scope| {
        let threads: Vec<_> = (0..THREADS).map(|_| scope.spawn(work)).collect();
        let done = threads.into_iter().filter_map(|thread| thread.join().ok());
        done.flatten().collect()
    })
}

fn row(name: &str, scene: Scene, nights: &[Outcome]) {
    let all = nights.len().max(1) as f32;
    let mean = |of: fn(&Outcome) -> f32| nights.iter().map(of).sum::<f32>() / all;
    let died = nights.iter().filter(|night| night.died.is_some()).count();
    println!(
        "| {name} | {} | {}/{} | {:.0} | {:.1} | {:.1} | {:.1} |",
        if scene.fights {
            "se défend"
        } else {
            "immobile"
        },
        nights.len() - died,
        nights.len(),
        mean(|night| night.taken),
        mean(|night| night.kills as f32),
        mean(|night| night.helped as f32),
        mean(|night| night.beaten as f32),
    );
}

fn costs(packs: &PackSet, content: &Content) {
    println!("\n| Équipe qui marche | Tick moyen (µs) | 99 % des ticks sous (µs) |\n|---|---|---|");
    let eight = [TEAMS[1].1, TEAMS[2].1, TEAMS[4].1].concat();
    let teams = [TEAMS[0], TEAMS[1], TEAMS[2], ("huit", eight.as_slice())];
    let (worlds, ticks) = COSTS;
    for (name, team) in teams {
        let costs: Vec<_> = (1..=worlds)
            .filter_map(|seed| Wilds::of(packs, content, seed, VIEW)?.cost(content, team, ticks))
            .collect();
        let mean = |of: &dyn Fn(usize) -> f64| {
            (0..costs.len()).map(of).sum::<f64>() / costs.len().max(1) as f64 * 1e6
        };
        println!(
            "| {name} | {:.0} | {:.0} |",
            mean(&|i| costs[i].mean.as_secs_f64()),
            mean(&|i| costs[i].worst.as_secs_f64()),
        );
    }
}

fn main() {
    let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../assets/packs");
    let packs = PackSet::discover(&dir, &mut Vec::new());
    let content = Content::load(&packs, &PackSet::default()).0;
    let args: Vec<u64> = std::env::args()
        .skip(1)
        .filter_map(|text| text.parse().ok())
        .collect();
    let worlds = args.first().copied().unwrap_or(24);
    let danger = args.get(3).map_or(100, |&danger| danger as u16);
    let gear = match args.get(2) {
        Some(1) => Gear::Iron,
        Some(2) => Gear::Diamond,
        _ => Gear::None,
    };
    println!(
        "| Équipe | Joueur | Nuits survécues | Vie perdue | Tués par le joueur | Tués par l'équipe | Familiers battus |\n|---|---|---|---|---|---|---|"
    );
    for fights in [true, false] {
        for (name, team) in TEAMS {
            let scene = Scene {
                gear,
                armour: args.get(1) == Some(&1),
                fights,
                lodging: Lodging::Wild,
                danger,
                team,
            };
            if fights || team.len() == 3 || team.is_empty() {
                row(name, scene, &play(&packs, &content, scene, worlds));
            }
        }
    }
    costs(&packs, &content);
}
