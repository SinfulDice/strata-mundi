#![allow(clippy::unwrap_used)]

use super::*;
use crate::content::Content;
use crate::pack::PackSet;
use std::path::PathBuf;

/// The game's own pack, with another over it made of `files`; what appears, and what was
/// wrong.
fn packed(name: &str, files: &[(&str, &str)]) -> (Content, Vec<String>) {
    let root = std::env::temp_dir().join(format!("strata-spawns-{name}-{}", std::process::id()));
    let pack = root.join("other");
    let manifest = "(namespace: \"other\", priority: 10)";
    for (path, text) in files.iter().chain(&[("pack.ron", manifest)]) {
        let file = pack.join(path);
        std::fs::create_dir_all(file.parent().unwrap()).unwrap();
        std::fs::write(file, text).unwrap();
    }
    let game = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../assets/packs");
    let packs = PackSet::joined(
        &PackSet::discover(&game, &mut Vec::new()),
        &PackSet::discover(&root, &mut Vec::new()),
    );
    let (content, errors) = Content::load(&packs, &PackSet::default());
    std::fs::remove_dir_all(root).unwrap();
    (content, errors.iter().map(ToString::to_string).collect())
}

fn rule<'a>(content: &'a Content, species: &str) -> Option<&'a SpawnRule> {
    let kind = content.entities.key(&species.parse().unwrap()).unwrap();
    content.spawning.rules.iter().find(|rule| rule.kind == kind)
}

#[test]
fn a_pack_replaces_and_removes_rules() {
    let zombie = r#"CreatureSpawn(creature: "strata:zombie", category: "strata:monsters",
        light: (0, 2), distance: (30, 50))"#;
    let (content, errors) = packed(
        "change",
        &[
            ("creature_spawns/strata/zombie.ron", zombie),
            ("remove.ron", "{\"creature_spawns\": [\"strata:cow\"]}"),
        ],
    );
    assert!(errors.is_empty(), "{errors:#?}");
    assert_eq!(rule(&content, "strata:zombie").unwrap().def.light, (0, 2));
    assert!(rule(&content, "strata:cow").is_none());
}

#[test]
fn a_wrong_file_is_told_and_leaves_the_one_before() {
    let base = r#"creature: "strata:zombie", category: "strata:monsters""#;
    for (rest, says) in [
        ("distance: (30, 50), light: (9, 3)", "light"),
        (
            r#"distance: (30, 50), helmets: [("strata:leather_cap", 0.7), ("strata:cloth_hood", 0.6)]"#,
            "helmets",
        ),
        ("distance: (30, 50), light: (3, 16)", "light"),
        ("distance: (30, 50), heights: (60, 50)", "heights"),
        ("distance: (30, 50), heights: (0, 512)", "heights"),
        ("distance: (30, 50), group: (0, 2), spread: 3", "group"),
        ("distance: (30, 50), group: (2, 9), spread: 3", "group"),
        ("distance: (30, 50), group: (2, 4)", "spread"),
        ("distance: (30, 50), group: (2, 4), spread: 30", "spread"),
        ("distance: (30, 50), weight: 0", "weight"),
        ("distance: (2, 50)", "distance"),
        ("distance: (50, 30)", "distance"),
        (
            "distance: (30, 50), habitat: Water, on: [\"strata:sand\"]",
            "`on`",
        ),
        ("distance: (30, 50), lihgt: (0, 3)", "lihgt"),
    ] {
        let text = format!("CreatureSpawn({base}, {rest})");
        let (content, errors) = packed("wrong", &[("creature_spawns/strata/zombie.ron", &text)]);
        assert_eq!(errors.len(), 1, "{rest}: {errors:#?}");
        assert!(
            errors[0].contains("zombie.ron") && errors[0].contains(says),
            "{errors:?}"
        );
        let kept = &rule(&content, "strata:zombie").unwrap().def;
        assert_eq!(kept.distance, (24.0, 72.0), "{rest}");
    }
}

#[test]
fn unknown_names_are_told_and_never_mean_anywhere() {
    let spawn = |creature: &str, category: &str, rest: &str| {
        let text =
            format!("CreatureSpawn(creature: \"{creature}\", category: \"{category}\", {rest})");
        let (content, errors) = packed("unknown", &[("creature_spawns/x.ron", &text)]);
        assert!(!errors.is_empty(), "{text}");
        let own = &content.spawning.rules;
        let there = own.iter().any(|rule| rule.def.distance == (30.0, 50.0));
        (errors.join("\n"), there)
    };
    let far = "distance: (30, 50)";
    let monsters = "strata:monsters";
    let zombie = "strata:zombie";
    for (creature, category, rest, says) in [
        (
            "strata:arrow",
            monsters,
            "",
            "unknown creature `strata:arrow`",
        ),
        (zombie, "x:none", "", "unknown spawn category `x:none`"),
        (zombie, "strata:animals", "", "already has another category"),
        (
            zombie,
            monsters,
            ", biomes: [\"x:sky\"]",
            "unknown biome `x:sky`",
        ),
        (
            zombie,
            monsters,
            ", dimensions: [\"x:up\"]",
            "unknown dimension `x:up`",
        ),
        (
            zombie,
            monsters,
            ", on: [\"x:rock\"]",
            "unknown block `x:rock`",
        ),
    ] {
        let (errors, there) = spawn(creature, category, &format!("{far}{rest}"));
        assert!(
            errors.contains(says) && errors.contains("x.ron"),
            "{errors}"
        );
        assert!(!there, "{says}");
    }
    let two = format!("{far}, biomes: [\"x:sky\", \"strata:plains\"]");
    let (_, there) = spawn(zombie, monsters, &two);
    assert!(there, "one good name is enough");
    let (errors, there) = spawn(zombie, monsters, "distance: (30, 150)");
    assert!(errors.contains("vanish at once") && !there, "{errors}");
}

#[test]
fn wrong_categories_are_told() {
    for (text, says) in [
        ("limit: 2000", "limit"),
        ("limit: 10, every: 0.01", "every"),
        ("limit: 10, settles: 1.5", "settles"),
        ("limit: 10, apart: Some(1.5)", "apart"),
        ("limit: 10, apart: Some(0.5)", "vanishes"),
        ("limit: 10, wild: Some((near: 0.6, even: 0.5))", "wild"),
        ("limit: 10, monsters: true, settles: 0.1", "settle"),
        (
            "limit: 10, settles: 0.1, vanishes: Some((from: 20, after: 5, beyond: 90))",
            "settle",
        ),
        (
            "limit: 10, vanishes: Some((from: 90, after: 5, beyond: 60))",
            "vanishes",
        ),
        (
            "limit: 10, vanishes: Some((from: 20, after: 5, beyond: 60, misplaced: Some(0)))",
            "vanishes",
        ),
        (
            "limit: 10, vanishes: Some((from: 20, after: 0, beyond: 60))",
            "vanishes",
        ),
    ] {
        let text = format!("SpawnCategory({text})");
        let (content, errors) = packed(
            "category",
            &[("spawn_categories/strata/monsters.ron", &text)],
        );
        assert_eq!(errors.len(), 1, "{text}: {errors:#?}");
        assert!(errors[0].contains(says), "{errors:?}");
        assert!(rule(&content, "strata:zombie").is_some());
    }
}

#[test]
fn categories_share_what_the_setting_allows() {
    let category = |limit| SpawnCategory {
        limit,
        monsters: false,
        every: 0.0,
        refill: None,
        settles: 0.0,
        vanishes: None,
        wild: None,
        apart: None,
    };
    let named = |name: &str, limit| (name.parse().unwrap(), category(limit));
    let spawning = Spawning {
        categories: vec![named("x:a", 60), named("x:b", 30), named("x:c", 1)],
        ..Spawning::default()
    };
    let limits = |most| [0, 1, 2].map(|index| spawning.limit(index, most));
    assert_eq!(limits(200), [60, 30, 1]);
    assert_eq!(limits(91), [60, 30, 1]);
    assert_eq!(limits(45), [30, 15, 0], "never more than allowed in all");
    for most in 0..=91 {
        assert_eq!(limits(most).iter().sum::<u32>(), most);
    }
    assert_eq!(limits(0), [0, 0, 0]);
    assert_eq!(spawning.limit(9, 100), 0);
}

#[test]
fn monsters_follow_the_calm_as_much_as_the_world_wants() {
    let wild = Wild {
        near: 0.25,
        even: 0.5,
        built: 0.0,
    };
    let shares = |danger| [1.0, 0.0].map(|calm| wild.share(calm, danger));
    assert_eq!(shares(0.0), [0.5, 0.5], "the same everywhere");
    assert_eq!(shares(1.0), [0.25, 1.0]);
    assert_eq!(shares(2.0), [0.25, 1.5], "a home stays a home");
    assert!(wild.share(0.5, 1.0) < 0.7);

    let refuge = Refuge {
        reach: 40.0,
        enough: 40.0,
        walls_at_most: 10.0,
        ..Refuge::default()
    };
    let calm = |signs: &[(f32, f32)]| {
        let sign = |&(weight, away)| {
            let wall = false;
            (sign(weight, wall), away)
        };
        refuge.calm(signs.iter().map(sign))
    };
    assert_eq!(calm(&[]), 0.0);
    assert_eq!(calm(&[(8.0, 0.0)]), 0.2, "one torch is no home");
    assert_eq!(calm(&[(20.0, 20.0)]), 0.25);
    assert_eq!(calm(&[(100.0, 40.0), (100.0, 90.0)]), 0.0);
    assert_eq!(calm(&[(100.0, 0.0), (100.0, 0.0)]), 1.0);
    let walls = |weight| {
        let wall = true;
        (sign(weight, wall), 0.0)
    };
    let built = [walls(8.0), walls(500.0)].into_iter();
    assert_eq!(refuge.calm(built), 0.25, "walls alone are no home");
}

#[test]
fn lights_and_buildings_are_signs_of_a_home_and_wrong_ones_are_told() {
    let (content, _) = packed("refuge", &[]);
    let weight = |name: &str| {
        let block = content.blocks.key(&name.parse().unwrap()).unwrap();
        content.spawning.refuge.sign(block).weight
    };
    for name in [
        "torch",
        "lantern",
        "campfire",
        "chest",
        "oak_door",
        "oak_planks",
        "red_bed",
        "blue_wool",
        "gray_concrete",
        "red_glass",
        "blue_terracotta",
    ] {
        assert!(weight(&format!("strata:{name}")) > 0.0, "{name}");
    }
    for name in [
        "air",
        "lava",
        "water",
        "fire",
        "stone",
        "oak_log",
        "portal",
        "terracotta",
        "orange_terracotta",
        "grass_block",
    ] {
        assert_eq!(weight(&format!("strata:{name}")), 0.0, "{name}");
    }
    for (text, says) in [
        (
            "reach: 2, enough: 10, light: 1, bright: 9, blocks: {}, walls: {}, walls_at_most: 1",
            "reach",
        ),
        (
            "reach: 20, enough: 10, light: 1, bright: 9, blocks: {\"x:y\": 1}, walls: {}, walls_at_most: 1",
            "x:y",
        ),
    ] {
        let text = format!("Refuge({text})");
        let (_, errors) = packed("no-refuge", &[("refuge.ron", &text)]);
        assert!(errors.len() == 1 && errors[0].contains(says), "{errors:?}");
    }
}

#[test]
fn a_refuge_may_leave_walls_out() {
    let text = "Refuge(reach: 20, enough: 10, light: 5, bright: 9, blocks: {})";
    let (content, errors) = packed("no-walls", &[("refuge.ron", text)]);
    assert!(errors.is_empty(), "{errors:?}");
    let sign = |name: &str| {
        let block = content.blocks.key(&name.parse().unwrap()).unwrap();
        content.spawning.refuge.sign(block).weight
    };
    assert_eq!(sign("strata:oak_planks"), 0.0);
    assert_eq!(sign("strata:torch"), 5.0);
}

#[test]
fn the_rules_of_the_game_are_right() {
    let (content, errors) = packed("own", &[]);
    assert!(errors.is_empty(), "{errors:#?}");
    let cow = rule(&content, "strata:cow").unwrap();
    let zombie = rule(&content, "strata:zombie").unwrap();
    let category = |rule: &SpawnRule| content.spawning.category(rule.category).unwrap();
    assert!(category(zombie).monsters && category(zombie).vanishes.is_some());
    assert!(!category(cow).monsters && category(cow).vanishes.is_none());
    assert!(cow.def.group.0 >= 2 && cow.is_its_hour(true) && !cow.is_its_hour(false));
    assert!(zombie.likes_light(0.0) && !zombie.likes_light(8.0));
}

#[test]
fn only_what_is_worn_on_the_head_makes_a_helmet() {
    let boots = r#"CreatureSpawn(creature: "strata:zombie", category: "strata:monsters",
        distance: (30, 50), helmets: [("strata:leather_boots", 0.1)])"#;
    let (_, errors) = packed("boots", &[("creature_spawns/strata/zombie.ron", boots)]);
    assert!(errors.len() == 1 && errors[0].contains("not worn on the head"));
}

fn sign(weight: f32, wall: bool) -> Sign {
    Sign {
        weight,
        wall,
        ..Sign::default()
    }
}

#[test]
fn a_furnace_is_built_even_lit_but_a_light_is_not() {
    let (content, _) = packed("lit", &[]);
    let refuge = &content.spawning.refuge;
    for name in ["furnace", "smoker", "blast_furnace"] {
        let first = (content
            .blocks
            .key(&format!("strata:{name}").parse().unwrap()))
        .unwrap();
        let states = (content.blocks.iter()).filter(|(key, _, block)| block.family(*key) == first);
        let lit: Vec<bool> = states
            .map(|(key, _, block)| (block.light_emission > 0, refuge.sign(key).built))
            .map(|(lit, built)| {
                assert!(built, "{name}");
                lit
            })
            .collect();
        assert!(lit.contains(&true) && lit.contains(&false), "{name}");
    }
    for name in ["torch", "glowstone", "lantern"] {
        let light = content
            .blocks
            .key(&format!("strata:{name}").parse().unwrap());
        assert!(!refuge.sign(light.unwrap()).built, "{name}");
    }
}
