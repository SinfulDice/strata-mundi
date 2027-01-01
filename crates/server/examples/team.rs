//! What companions bring to a player who defends themselves all night, and what they cost
//! (`docs/regles/equilibrage.md`): `cargo run --release -p strata-server --example team
//! [worlds] [armour] [gear] [danger]`. Every team plays the same worlds; `armour` at 1 gives iron
//! plates, at 2 diamond ones; `gear` dresses the companions, in iron at 1, in diamond at 2;
//! `danger`: the world option, in percent.
//! As for `nights`, this compares teams, it does not tell how the game feels.

use std::path::Path;
use strata_core::content::Content;
use strata_core::pack::PackSet;
use strata_server::spawn_bench::{
    Armour, Arms, Gear, Ground, Lodging, Outcome, Scene, Wilds, series,
};

const VIEW: u32 = 7;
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

fn lost(seed: u64) -> String {
    format!("world {seed} could not be played")
}

fn play(
    ground: &Ground,
    content: &Content,
    scene: Scene,
    worlds: u64,
) -> Result<Vec<Outcome>, String> {
    let nights = series(worlds, |seed| {
        Wilds::of(ground, content, seed, VIEW)?.night(content, scene)
    });
    nights.map_err(lost)
}

fn row(name: &str, scene: Scene, nights: &[Outcome]) {
    let all = nights.len().max(1) as f32;
    let mean = |of: fn(&Outcome) -> f32| nights.iter().map(of).sum::<f32>() / all;
    let died = nights.iter().filter(|night| night.died.is_some()).count();
    println!(
        "| {name} | {} | {}/{} | {:.0} | {:.1} | {:.1} | {:.1} |",
        if scene.arms != Arms::None {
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

fn costs(ground: &Ground, content: &Content) -> Result<(), String> {
    println!("\n| Équipe qui marche | Tick moyen (µs) | 99 % des ticks sous (µs) |\n|---|---|---|");
    let eight = [TEAMS[1].1, TEAMS[2].1, TEAMS[4].1].concat();
    let teams = [TEAMS[0], TEAMS[1], TEAMS[2], ("huit", eight.as_slice())];
    let (worlds, ticks) = COSTS;
    for (name, team) in teams {
        let costs: Vec<_> = (1..=worlds)
            .map(|seed| {
                let wilds = Wilds::of(ground, content, seed, VIEW);
                let cost = wilds.and_then(|mut wilds| wilds.cost(content, team, ticks));
                cost.ok_or_else(|| lost(seed))
            })
            .collect::<Result<_, _>>()?;
        let mean = |of: &dyn Fn(usize) -> f64| {
            (0..costs.len()).map(of).sum::<f64>() / costs.len().max(1) as f64 * 1e6
        };
        println!(
            "| {name} | {:.0} | {:.0} |",
            mean(&|i| costs[i].mean.as_secs_f64()),
            mean(&|i| costs[i].worst.as_secs_f64()),
        );
    }
    Ok(())
}

fn main() -> Result<(), String> {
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
    let ground = Ground::read(&packs, &content).ok_or("no packs")?;
    for arms in [Arms::Sword, Arms::None] {
        for (name, team) in TEAMS {
            let scene = Scene {
                gear,
                armour: match args.get(1) {
                    Some(1) => Armour::Iron,
                    Some(2) => Armour::Diamond,
                    _ => Armour::None,
                },
                arms,
                lodging: Lodging::Wild,
                danger,
                team,
            };
            if arms != Arms::None || team.len() == 3 || team.is_empty() {
                row(name, scene, &play(&ground, &content, scene, worlds)?);
            }
        }
    }
    costs(&ground, &content)
}
