//! Who lives around a player who stands still, day after day, to balance animals and those
//! who hunt them (`docs/regles/equilibrage.md`):
//! `cargo run --release -p strata-server --example census [days] [view] [most] [sated] [night]`.
//! `most` is the setting « Most creatures » (40 on the DS), `sated` the seconds between two
//! hunts, those of the packs if left out; with `night` at 1, days end at midnight.

use std::collections::BTreeMap;
use std::path::Path;
use std::sync::Arc;
use strata_core::content::Content;
use strata_core::pack::PackSet;
use strata_protocol::MAX_CREATURE_LIMIT;
use strata_server::spawn_bench::{Ground, Wilds, series};

const HALF_DAY: u32 = 12_000;

struct Setting {
    days: u32,
    view: u32,
    most: u32,
    at_night: bool,
}

/// How many of each species there are at the end of each day, noon of the first at 0.
fn live(ground: &Ground, content: &Content, seed: u64, setting: &Setting) -> Option<Vec<Count>> {
    let mut wilds = Wilds::of(ground, content, seed, setting.view)?;
    wilds.set_limit(setting.most);
    wilds.set_night(false);
    let mut days = vec![wilds.kinds(content)];
    for _ in 0..setting.days {
        for night in [true, false] {
            wilds.set_night(night);
            (0..HALF_DAY).for_each(|_| wilds.live());
            if night && setting.at_night {
                break;
            }
        }
        days.push(wilds.kinds(content));
    }
    Some(days)
}

type Count = BTreeMap<String, usize>;

fn main() -> Result<(), String> {
    let args: Vec<u32> = std::env::args()
        .skip(1)
        .filter_map(|text| text.parse().ok())
        .collect();
    let arg = |index: usize, usual: u32| args.get(index).copied().unwrap_or(usual);
    let setting = Setting {
        days: arg(0, 0),
        view: arg(1, 8),
        most: arg(2, MAX_CREATURE_LIMIT),
        at_night: arg(4, 0) == 1,
    };
    let packs = PackSet::discover(Path::new("assets/packs"), &mut Vec::new());
    let mut content = Content::load(&packs, &PackSet::default()).0;
    if let Some(&sated) = args.get(3) {
        for (.., species) in content.entities.iter_mut() {
            if let Some(mind) = &mut species.mind {
                Arc::make_mut(mind).sated = sated as f32;
            }
        }
    }
    let ground = Ground::read(&packs, &content).ok_or("no packs")?;
    let seeds: u64 = if setting.days == 0 { 16 } else { 8 };
    let mut sums: BTreeMap<String, Vec<usize>> = BTreeMap::new();
    let worlds = series(seeds, |seed| live(&ground, &content, seed, &setting));
    for world in worlds.map_err(|seed| format!("world {seed} could not be played"))? {
        for (day, count) in world.iter().enumerate() {
            for (name, n) in count {
                let days = sums.entry(name.clone());
                days.or_insert_with(|| vec![0; setting.days as usize + 1])[day] += n;
            }
        }
    }
    for (name, days) in sums {
        let means = days
            .iter()
            .map(|&n| format!("{:.1}", n as f64 / seeds as f64));
        println!("{name}: {}", means.collect::<Vec<_>>().join(" "));
    }
    Ok(())
}
