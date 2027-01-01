//! What its gear brings to an attacker fighting alone (`docs/regles/equilibrage.md`):
//! `cargo run --release -p strata-server --example duels -- [duels]`. Zombies come one,
//! then two, then three at a time until it is beaten; every line has the same seeds. The
//! differences are those to the bare one, seed by seed.

use std::path::Path;
use strata_core::content::Content;
use strata_core::pack::PackSet;
use strata_server::spawn_bench::{Duel, Gear, Ground, Part, Wilds, mean_error, series};

const SPECIES: [&str; 3] = ["strata:wolf", "strata:dog", "strata:wildcat"];
const WORN: [(&str, Gear, Part); 9] = [
    ("nu", Gear::None, Part::All),
    ("fer, armure", Gear::Iron, Part::Armour),
    ("fer, collier", Gear::Iron, Part::Collar),
    ("fer, crocs", Gear::Iron, Part::Harness),
    ("fer, tout", Gear::Iron, Part::All),
    ("diamant, armure", Gear::Diamond, Part::Armour),
    ("diamant, collier", Gear::Diamond, Part::Collar),
    ("diamant, crocs", Gear::Diamond, Part::Harness),
    ("diamant, tout", Gear::Diamond, Part::All),
];

fn shown(values: &[f32]) -> String {
    let (mean, error) = mean_error(values);
    format!("{mean:.2} ± {error:.2}")
}

fn main() -> Result<(), String> {
    let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../assets/packs");
    let packs = PackSet::discover(&dir, &mut Vec::new());
    let content = Content::load(&packs, &PackSet::default()).0;
    let ground = Ground::read(&packs, &content).ok_or("no packs")?;
    let duels = std::env::args().nth(1).and_then(|count| count.parse().ok());
    println!(
        "| Familier | Porte | Zombies tués | Écart avec nu | Secondes par zombie | Vie perdue par zombie |"
    );
    println!("|---|---|---|---|---|---|");
    for species in SPECIES {
        let mut bare: Vec<Duel> = Vec::new();
        for (name, gear, part) in WORN {
            let fought = series(duels.unwrap_or(200), |seed| {
                Wilds::duel(&ground, &content, species, (gear, part), seed)
            });
            let fought = fought.map_err(|seed| format!("duel {seed} could not be fought"))?;
            let of = |of: fn(&Duel) -> f32| fought.iter().map(of).collect::<Vec<f32>>();
            // Over all the duels: one without a kill has no time by kill.
            let kills = of(|duel| duel.kills).iter().sum::<f32>().max(1.0);
            let by_kill = |one: fn(&Duel) -> f32| of(one).iter().sum::<f32>() / kills;
            if gear == Gear::None {
                bare.clone_from(&fought);
            }
            let gained: Vec<f32> = (fought.iter().zip(&bare))
                .map(|(worn, bare)| worn.kills - bare.kills)
                .collect();
            println!(
                "| {species} | {name} | {} | {} | {:.1} | {:.1} |",
                shown(&of(|duel| duel.kills)),
                shown(&gained),
                by_kill(|duel| duel.seconds),
                by_kill(|duel| duel.lost),
            );
        }
    }
    Ok(())
}
