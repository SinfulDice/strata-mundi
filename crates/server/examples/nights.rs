//! Simulated nights, to balance the monsters (`docs/regles/equilibrage.md`):
//! `cargo run --release -p strata-server --example nights [nights] [limit,every,most,apart]…`.
//! Each setting plays the same worlds; without any, that of the packs. `limit` and `every`
//! are those of the monsters, `most` the setting « Most creatures » (40 on the DS).
//! A player who stands still is no real player: this compares settings, it does not tell
//! how the game feels.

use std::path::Path;
use std::sync::atomic::{AtomicU64, Ordering};
use strata_core::content::Content;
use strata_core::pack::PackSet;
use strata_protocol::MAX_CREATURE_LIMIT;
use strata_server::spawn_bench::{Gear, Lodging, Outcome, Scene, Wilds};

const VIEW: u32 = 7;
/// Worlds played at once.
const THREADS: usize = 3;

#[derive(Clone, Copy)]
struct Setting {
    /// Monsters at most, and seconds between two waves; those of the packs if `None`.
    monsters: Option<(u32, f32)>,
    most: u32,
    /// Share across a roof, 1 for as many as before there was one; else as the packs say.
    apart: Option<f32>,
}

impl Setting {
    fn read(text: &str) -> Option<Self> {
        let mut parts = text.split(',');
        let limit = parts.next()?.parse().ok()?;
        let every = parts.next()?.parse().ok()?;
        let most = parts.next().and_then(|most| most.parse().ok());
        Some(Self {
            monsters: Some((limit, every)),
            most: most.unwrap_or(MAX_CREATURE_LIMIT),
            apart: parts.next().and_then(|share| share.parse().ok()),
        })
    }

    fn apply(self, content: &mut Content) {
        let categories = content.spawning.categories.iter_mut();
        for (_, category) in categories.filter(|(_, category)| category.monsters) {
            if let Some((limit, every)) = self.monsters {
                (category.limit, category.every) = (limit, every);
            }
            category.apart = self.apart.or(category.apart);
        }
    }
}

fn play(
    packs: &PackSet,
    content: &Content,
    setting: Setting,
    scene: Scene,
    nights: u64,
) -> Vec<Outcome> {
    let next = AtomicU64::new(1);
    let work = || {
        let mut done = Vec::new();
        loop {
            let seed = next.fetch_add(1, Ordering::Relaxed);
            if seed > nights {
                return done;
            }
            if let Some(mut wilds) = Wilds::of(packs, content, seed, VIEW) {
                wilds.set_limit(setting.most);
                done.push(wilds.night(content, scene));
            }
        }
    };
    std::thread::scope(|scope| {
        let threads: Vec<_> = (0..THREADS).map(|_| scope.spawn(work)).collect();
        let done = threads.into_iter().filter_map(|thread| thread.join().ok());
        let done: Vec<Outcome> = done.flatten().collect();
        if done.len() as u64 != nights {
            eprintln!("{} of {nights} worlds only: not a result", done.len());
        }
        done
    })
}

fn median(mut values: Vec<f32>) -> f32 {
    values.sort_by(f32::total_cmp);
    values.get(values.len() / 2).copied().unwrap_or(0.0)
}

/// Where the true share most likely is (19 times out of 20), in percent: Wilson's interval.
fn likely(count: usize, all: usize) -> (f32, f32) {
    const Z: f32 = 1.96;
    let (n, share) = (all.max(1) as f32, count as f32 / all.max(1) as f32);
    let middle = share + Z * Z / (2.0 * n);
    let half = Z * (share * (1.0 - share) / n + Z * Z / (4.0 * n * n)).sqrt();
    let scale = 100.0 / (1.0 + Z * Z / n);
    ((middle - half) * scale, (middle + half) * scale)
}

fn row(scene: Scene, nights: &[Outcome]) {
    let deaths: Vec<f32> = nights.iter().filter_map(|night| night.died).collect();
    let survived = nights.len() - deaths.len();
    let (low, high) = likely(survived, nights.len());
    let middle = |of: fn(&Outcome) -> f32| median(nights.iter().map(of).collect());
    let died = match deaths.is_empty() {
        true => "—".to_owned(),
        false => format!("{:.1} min", median(deaths)),
    };
    println!(
        "| {} | {} % | {} | {} | {survived}/{} ({low:.0} à {high:.0} %) | {died} | {:.0} | {:.0} | {:.0} | {:.0} | {:.0} |",
        match scene.lodging {
            Lodging::Wild => "nature",
            Lodging::Camp => "camp",
            Lodging::House => "maison",
        },
        scene.danger,
        if scene.fights {
            "se défend"
        } else {
            "immobile"
        },
        if scene.armour { "oui" } else { "non" },
        nights.len(),
        middle(|night| night.taken),
        middle(|night| night.kills as f32),
        middle(|night| night.outside),
        middle(|night| night.most as f32),
        middle(|night| night.covered),
    );
}

fn main() {
    let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../assets/packs");
    let packs = PackSet::discover(&dir, &mut Vec::new());
    let mut args = std::env::args().skip(1).peekable();
    let nights = args
        .next()
        .and_then(|count| count.parse().ok())
        .unwrap_or(16);
    // With settings to compare, only what the balance aims at; else every scene.
    let compared = args.peek().is_some();
    let ours = Setting {
        monsters: None,
        most: MAX_CREATURE_LIMIT,
        apart: None,
    };
    let settings: Vec<Setting> = match compared {
        true => args.filter_map(|text| Setting::read(&text)).collect(),
        false => vec![ours],
    };
    let places: &[_] = match compared {
        true => &[(Lodging::Wild, 100)],
        false => &[
            (Lodging::Wild, 100),
            (Lodging::Camp, 100),
            (Lodging::House, 100),
            (Lodging::House, 200),
            (Lodging::Wild, 0),
            (Lodging::Wild, 200),
        ],
    };
    for setting in settings {
        let mut content = Content::load(&packs, &PackSet::default()).0;
        setting.apply(&mut content);
        if let Some((limit, every)) = setting.monsters {
            println!(
                "
{limit} monstres, {every} s, {} créatures au plus, part {:?}",
                setting.most, setting.apart
            );
        }
        println!(
            "| Lieu | Danger | Joueur | Armure de fer | Survit (95 %) | Mort | Vie perdue | Tués | Dehors | Dehors au plus | Sous terre |"
        );
        println!("|---|---|---|---|---|---|---|---|---|---|---|");
        for &(lodging, danger) in places {
            for (fights, armour) in [(false, true), (true, false), (true, true)] {
                let scene = Scene {
                    gear: Gear::None,
                    armour,
                    fights,
                    lodging,
                    danger,
                    team: &[],
                };
                if fights || !compared {
                    row(scene, &play(&packs, &content, setting, scene, nights));
                }
            }
        }
    }
}
