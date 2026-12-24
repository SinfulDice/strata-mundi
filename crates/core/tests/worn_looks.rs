//! Packs that change what the base pack shows on who wears it.
#![allow(clippy::unwrap_used)]

use std::path::{Path, PathBuf};
use strata_core::content::{Content, SeenItem};
use strata_core::pack::PackSet;
use strata_core::rig::{AnimationInput, AnimationState};

const BASE: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/../../assets/packs");
const CHESTPLATE: &str = "strata:iron_plate_chestplate";

/// The game under a pack `mod` made of `files`, and what is wrong with it.
fn game_with(files: &[(&str, &str)]) -> (Content, Vec<String>) {
    let dir = temp_dir(files);
    for (name, text) in files.iter().chain([&(
        "pack.ron",
        "(namespace: \"mod\", version: \"1.0.0\", priority: 5)",
    )]) {
        let path = dir.join("mod").join(name);
        std::fs::create_dir_all(path.parent().unwrap()).unwrap();
        std::fs::write(path, text).unwrap();
    }
    let mut errors = Vec::new();
    let base = PackSet::discover(Path::new(BASE), &mut errors);
    let packs = PackSet::named(&dir, &["mod".to_owned()], &mut errors);
    let (content, more) = Content::load(&base, &packs);
    std::fs::remove_dir_all(&dir).unwrap();
    errors.extend(more);
    (content, errors.iter().map(ToString::to_string).collect())
}

fn temp_dir(files: &[(&str, &str)]) -> PathBuf {
    let sum: usize = files.iter().map(|(_, text)| text.len()).sum();
    std::env::temp_dir().join(format!("strata-worn-{}-{sum}", std::process::id()))
}

/// Rig and skin of everything `names` show over the model `over`.
fn shown(content: &Content, names: &[&str], over: &str) -> Vec<(String, Option<String>)> {
    let worn: Vec<_> = (names.iter())
        .map(|name| {
            let id = content.items.key(&name.parse().unwrap()).unwrap();
            let slot = content.items.get(id).unwrap().equip.unwrap();
            (slot, SeenItem::from(id))
        })
        .collect();
    let over = content.rigs.key(&over.parse().unwrap()).unwrap();
    let layers = content.worn_looks.over(&worn, over);
    layers
        .map(|(layer, _)| {
            let skin = layer.skin.as_ref().map(ToString::to_string);
            (layer.rig.to_string(), skin)
        })
        .collect()
}

fn plate() -> Vec<(String, Option<String>)> {
    vec![("strata:plate_chest".to_owned(), None)]
}

#[test]
fn a_look_with_a_mistake_keeps_the_one_of_the_base_pack() {
    let look = r#"WornLook(skin: "mod:typo",
        items: {"strata:iron_plate_chestplate": ["strata:light_chest"]})"#;
    let (content, errors) = game_with(&[("worn_looks/plate.ron", look)]);
    assert_eq!(errors.len(), 1, "{errors:?}");
    assert!(errors[0].contains("unknown skin `mod:typo`"), "{errors:?}");
    assert_eq!(shown(&content, &[CHESTPLATE], "strata:player"), plate());
}

#[test]
fn a_look_made_for_a_monster_leaves_that_of_the_player() {
    let rig = r#"Rig(skin: "strata:plate_armor", texture_size: (64, 64), over: "strata:zombie",
        bones: [(name: "body", cubes: [(from: (-4, 12, -2), size: (8, 12, 4), uv: (0, 16))])])"#;
    let look = r#"WornLook(skins: {"mod:golem_chest": "strata:gold_plate_armor"},
        items: {"strata:iron_plate_chestplate": ["mod:golem_chest"]})"#;
    let files = [
        ("rigs/golem_chest.ron", rig),
        ("worn_looks/golem.ron", look),
    ];
    let (content, errors) = game_with(&files);
    assert!(errors.is_empty(), "{errors:?}");
    assert_eq!(shown(&content, &[CHESTPLATE], "strata:player"), plate());
    assert_eq!(
        shown(&content, &[CHESTPLATE], "strata:player_hands").len(),
        1
    );
    let golem = (
        "mod:golem_chest".to_owned(),
        Some("strata:gold_plate_armor".to_owned()),
    );
    assert_eq!(shown(&content, &[CHESTPLATE], "strata:zombie"), [golem]);
}

#[test]
fn only_what_shows_covers_something_else() {
    let worn = [CHESTPLATE, "strata:amulet_of_short_breath"];
    let covered = game_with(&[]).0;
    assert_eq!(shown(&covered, &worn, "strata:player"), plate());
    let hidden = r#"WornLook(items: {"strata:iron_plate_chestplate": []})"#;
    let (content, errors) = game_with(&[("worn_looks/plate.ron", hidden)]);
    assert!(errors.is_empty(), "{errors:?}");
    let amulet = ("strata:amulet".to_owned(), None);
    assert_eq!(shown(&content, &worn, "strata:player"), [amulet]);
}

#[test]
fn a_rig_named_for_nothing_is_reported() {
    let look = r#"WornLook(items: {"strata:wool_cloak": ["strata:cloak"]},
        unless: {"strata:claok": [Back]})"#;
    let errors = game_with(&[("worn_looks/cloak.ron", look)]).1;
    assert_eq!(errors.len(), 1, "{errors:?}");
    assert!(errors[0].contains("`strata:claok`"), "{errors:?}");
}

/// A pack made before cloaks: its animation of the player does not know them.
#[test]
fn an_older_animation_still_moves_the_player() {
    let path = Path::new(BASE).join("strata/animations/player.ron");
    let text = std::fs::read_to_string(path).unwrap();
    let old: Vec<_> = text
        .lines()
        .filter(|line| !line.contains("(role: \"cape"))
        .collect();
    let (content, errors) = game_with(&[("animations/strata/player.ron", &old.join("\n"))]);
    assert_eq!(errors.len(), 2, "{errors:?}");
    assert!(errors.iter().all(|error| error.contains("moves no role")));
    let rig = (content.rigs).by_identifier(&"strata:player".parse().unwrap());
    let rig = rig.unwrap();
    let mut state = AnimationState::new(0);
    let walking = AnimationInput {
        speed: 4.0,
        ..Default::default()
    };
    let leg = rig.bone("left_leg").unwrap();
    let mut widest = 0.0_f32;
    for _ in 0..60 {
        state.advance(&rig.motion, &walking, 0.02);
        let mut pose = Vec::new();
        rig.pose(&state, 1.0, &mut pose);
        widest = widest.max(pose[leg].matrix3.y_axis.z.abs());
    }
    assert!(widest > 0.2, "{widest}");
}
