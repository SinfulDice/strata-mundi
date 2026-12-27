//! Simulated nights, to balance the monsters (`docs/regles/equilibrage.md`):
//! `cargo run --release -p strata-server --example nights [seeds]`. A player who stands
//! still is no real player: this compares settings, it does not tell how the game feels.

use std::path::Path;
use strata_core::content::Content;
use strata_core::pack::PackSet;
use strata_server::spawn_bench::{Outcome, Scene, Wilds};

fn median(mut values: Vec<f32>) -> f32 {
    values.sort_by(f32::total_cmp);
    values.get(values.len() / 2).copied().unwrap_or(0.0)
}

fn main() {
    let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../assets/packs");
    let packs = PackSet::discover(&dir, &mut Vec::new());
    let content = Content::load(&packs, &PackSet::default()).0;
    let seeds: u64 = std::env::args()
        .nth(1)
        .and_then(|count| count.parse().ok())
        .unwrap_or(8);
    println!(
        "| Lieu | Danger | Joueur | Armure | Survit | Mort (min) | Vie la plus basse | Vie perdue | Tués | Monstres dehors |"
    );
    println!("|---|---|---|---|---|---|---|---|---|---|");
    let scenes = [(false, 100), (true, 100), (false, 0), (false, 200)];
    for (home, danger) in scenes {
        for (fights, armour) in [(false, false), (false, true), (true, false), (true, true)] {
            let scene = Scene {
                armour,
                fights,
                home,
                danger,
            };
            let nights: Vec<Outcome> = (1..=seeds)
                .filter_map(|seed| Some(Wilds::new(&packs, seed, 7)?.night(&content, scene)))
                .collect();
            let deaths: Vec<f32> = nights.iter().filter_map(|night| night.died).collect();
            let middle = |of: fn(&Outcome) -> f32| median(nights.iter().map(of).collect());
            println!(
                "| {} | {danger} % | {} | {} | {}/{} | {} | {:.0} | {:.0} | {:.0} | {:.0} |",
                if home { "refuge" } else { "nature" },
                if fights { "se défend" } else { "immobile" },
                if armour { "plates de fer" } else { "aucune" },
                nights.len() - deaths.len(),
                nights.len(),
                if deaths.is_empty() {
                    "—".to_owned()
                } else {
                    format!("{:.1}", median(deaths))
                },
                middle(|night| night.lowest),
                middle(|night| night.taken),
                middle(|night| night.kills as f32),
                middle(|night| night.most as f32),
            );
        }
    }
}
