//! Simulated nights, to balance the monsters (`docs/regles/equilibrage.md`):
//! `cargo run --release -p strata-server --example nights -- [nights] [words]…`
//! Words choose the lines: places (`wild`, `camp`, `house`, `cave`, `torch`), armour (`bare`,
//! `iron`, `diamond`), arms (`still`, `sword`, `bow`), a danger in percent (`0`, `200`), and
//! `ds` for 40 creatures at most. Without any of a kind: the usual ones. Every line plays the
//! same worlds; the same line may still differ by a world or two from one run to another.
//! The player is very simple: this compares settings, it does not tell how the game feels.

use std::path::Path;
use strata_core::content::Content;
use strata_core::pack::PackSet;
use strata_protocol::MAX_CREATURE_LIMIT;
use strata_server::spawn_bench::{
    Armour, Arms, Gear, Ground, Lodging, Outcome, Scene, Wilds, likely, median, series,
};

const VIEW: u32 = 7;
const DS: u32 = 40;
const PLACES: [(&str, Lodging, &str); 5] = [
    ("wild", Lodging::Wild, "nature"),
    ("camp", Lodging::Camp, "camp"),
    ("house", Lodging::House, "maison"),
    ("cave", Lodging::Cave, "grotte"),
    ("torch", Lodging::LitCave, "grotte, une torche"),
];
const ARMOURS: [(&str, Armour, &str); 3] = [
    ("bare", Armour::None, "aucune"),
    ("iron", Armour::Iron, "fer"),
    ("diamond", Armour::Diamond, "diamant"),
];
const ARMS: [(&str, Arms, &str); 3] = [
    ("still", Arms::None, "immobile"),
    ("sword", Arms::Sword, "épée"),
    ("bow", Arms::Bow, "arc"),
];

/// Those named, or all of them.
fn chosen<T: Copy>(all: &[(&str, T, &'static str)], words: &[String]) -> Vec<(T, &'static str)> {
    let named = |word: &str| words.iter().any(|other| other == word);
    let any = all.iter().any(|(word, ..)| named(word));
    (all.iter())
        .filter(|(word, ..)| !any || named(word))
        .map(|&(_, one, name)| (one, name))
        .collect()
}

/// To whom the health went, the worst first.
fn blame(nights: &[Outcome]) -> String {
    let mut all = std::collections::BTreeMap::<&str, f32>::new();
    for (name, lost) in nights.iter().flat_map(|night| &night.by) {
        *all.entry(name).or_default() += lost;
    }
    let total = all.values().sum::<f32>().max(1.0);
    let mut all: Vec<_> = all.into_iter().collect();
    all.sort_by(|a, b| b.1.total_cmp(&a.1));
    (all.iter().take(5))
        .map(|(name, lost)| format!("{name} {:.0}", 100.0 * lost / total))
        .collect::<Vec<_>>()
        .join(", ")
}

fn row(name: &str, nights: &[Outcome]) {
    let deaths: Vec<f32> = nights.iter().filter_map(|night| night.died).collect();
    let survived = nights.len() - deaths.len();
    let (low, high) = likely(survived, nights.len());
    let middle = |of: fn(&Outcome) -> f32| median(nights.iter().map(of).collect());
    let died = match deaths.is_empty() {
        true => "—".to_owned(),
        false => format!("{:.1} min", median(deaths)),
    };
    println!(
        "| {name} | {survived}/{} ({low:.0} à {high:.0} %) | {died} | {:.0} | {:.0} | {:.0} | {:.0} | {} |",
        nights.len(),
        middle(|night| night.taken),
        middle(|night| night.kills as f32),
        middle(|night| night.outside),
        middle(|night| night.covered),
        blame(nights),
    );
}

fn main() -> Result<(), String> {
    let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../assets/packs");
    let packs = PackSet::discover(&dir, &mut Vec::new());
    let content = Content::load(&packs, &PackSet::default()).0;
    let ground = Ground::read(&packs, &content).ok_or("no packs")?;
    let mut words: Vec<String> = std::env::args().skip(1).collect();
    let nights = (words.first()).and_then(|word| word.parse().ok());
    if nights.is_some() {
        words.remove(0);
    }
    let danger = words.iter().find_map(|word| word.parse().ok());
    let danger = danger.unwrap_or(100);
    let ds = words.iter().any(|word| word == "ds");
    println!(
        "| Lieu | Danger | Armure | Joueur | Survit (95 %) | Mort | Vie perdue | Tués | Dehors | Sous un toit | Vie perdue par (%) |"
    );
    println!("|---|---|---|---|---|---|---|---|---|---|---|");
    for (lodging, place) in chosen(&PLACES, &words) {
        for (armour, worn) in chosen(&ARMOURS, &words) {
            for (arms, player) in chosen(&ARMS, &words) {
                let scene = Scene {
                    armour,
                    arms,
                    lodging,
                    danger,
                    team: &[],
                    gear: Gear::None,
                };
                let played = series(nights.unwrap_or(48), |seed| {
                    let mut wilds = Wilds::of(&ground, &content, seed, VIEW)?;
                    wilds.set_limit(if ds { DS } else { MAX_CREATURE_LIMIT });
                    Some(wilds.night(&content, scene))
                });
                let played = played.map_err(|seed| format!("world {seed} could not be made"))?;
                let all = played.len();
                let played: Vec<Outcome> = played.into_iter().flatten().collect();
                if played.len() < all {
                    let without = all - played.len();
                    println!(
                        "<!-- {place}: {without} worlds of {all} without a cave, left out -->"
                    );
                }
                let ds = if ds { ", DS" } else { "" };
                row(
                    &format!("{place}{ds} | {danger} % | {worn} | {player}"),
                    &played,
                );
            }
        }
    }
    Ok(())
}
