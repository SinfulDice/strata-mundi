use super::*;
use std::path::Path;
use strata_core::pack::PackSet;

fn content() -> Content {
    let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../assets/packs");
    let packs = PackSet::discover(&dir, &mut Vec::new());
    Content::load(&packs, &PackSet::default()).0
}

fn view(effect: &str, seconds_left: Option<u32>, harmful: bool) -> EffectView {
    EffectView {
        effect: format!("strata:{effect}").parse().unwrap(),
        seconds_left,
        harmful,
    }
}

#[test]
fn the_hud_names_the_worst_and_counts_the_others() {
    let content = content();
    let effects = [
        view("haste", Some(9), false),
        view("poison", Some(4), true),
        view("healing", Some(6), false),
        view("weary", None, true),
        view("steadfast", Some(5), false),
    ];
    let line = |count| line_of(&effects[..count], &content, "fr");
    assert_eq!(line(0), None);
    assert_eq!(line(1).unwrap(), "Hâte 9 s");
    assert_eq!(line(2).unwrap(), "Poison 4 s, Hâte 9 s");
    assert_eq!(line(5).unwrap(), "Lassitude, Poison 4 s, Hâte 9 s, +2");
}

#[test]
fn the_sheet_says_how_to_lift_every_curse() {
    let content = content();
    for (id, def) in &content.survival.effects {
        for language in ["fr", "en", "lol"] {
            let bears = [EffectView {
                effect: id.clone(),
                seconds_left: (!def.is_curse()).then_some(3),
                harmful: def.harmful,
            }];
            let sheet = effects_sheet(&bears, &content, language);
            let (name, about) = sheet.split_once('\n').unwrap();
            assert!(
                !name.contains("strata") && about.len() > 10,
                "{id}: {sheet}"
            );
        }
    }
}
