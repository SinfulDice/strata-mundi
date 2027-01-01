//! What a dark and empty room brings beside the caves of the world
//! (`docs/regles/equilibrage.md`):
//! `cargo run --release -p strata-server --example farms [worlds] [minutes]`.

use std::path::Path;
use strata_core::content::Content;
use strata_core::pack::PackSet;
use strata_server::spawn_bench::{Ground, Wilds};

const VIEW: u32 = 7;

fn main() {
    let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../assets/packs");
    let packs = PackSet::discover(&dir, &mut Vec::new());
    let content = Content::load(&packs, &PackSet::default()).0;
    let Some(ground) = Ground::read(&packs, &content) else {
        return;
    };
    let mut numbers = std::env::args()
        .skip(1)
        .filter_map(|text| text.parse().ok());
    let worlds: u32 = numbers.next().unwrap_or(12);
    let minutes = numbers.next().unwrap_or(10);
    for most in [200, 40] {
        for night in [false, true] {
            let harvests: Vec<_> = (1..=u64::from(worlds))
                .filter_map(|seed| {
                    let mut wilds = Wilds::of(&ground, &content, seed, VIEW)?;
                    wilds.set_limit(most);
                    wilds.farm(&content, night, minutes)
                })
                .collect();
            let mut rates: Vec<f32> = harvests.iter().map(|harvest| harvest.a_minute).collect();
            rates.sort_by(f32::total_cmp);
            let mean = |of: fn(&strata_server::spawn_bench::Harvest) -> f32| {
                harvests.iter().map(of).sum::<f32>() / harvests.len().max(1) as f32
            };
            println!(
                "{most} creatures, night {night}: {:.2} a minute on average, elsewhere {:.0} outside and {:.0} under a roof; {rates:?}",
                mean(|harvest| harvest.a_minute),
                mean(|harvest| harvest.outside as f32),
                mean(|harvest| harvest.covered as f32),
            );
        }
    }
}
