#![allow(clippy::unwrap_used)]

use super::*;
use crate::content::{Content, ProjectileDef};
use crate::pack::PackSet;
use crate::physics::TICK;
use glam::DVec3;
use std::path::PathBuf;

/// The game's own pack, with another over it made of `files`; its minds, and what was wrong.
fn packed(name: &str, files: &[(&str, &str)]) -> (Content, Vec<String>) {
    let root = std::env::temp_dir().join(format!("strata-minds-{name}-{}", std::process::id()));
    let pack = root.join("other");
    std::fs::create_dir_all(&pack).unwrap();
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

fn names(content: &Content, species: &str) -> Vec<String> {
    let species = content.entities.by_identifier(&species.parse().unwrap());
    let mind = species.unwrap().mind.as_ref();
    mind.map_or_else(Vec::new, |mind| {
        mind.behaviors
            .iter()
            .map(|(name, _)| name.clone())
            .collect()
    })
}

#[test]
fn a_pack_adds_changes_and_takes_away_behaviors() {
    let change = r#"MindChange(
        minds: ["strata:cow"],
        set: {
            "stroll": (does: Wander(range: 3, home: 5), weight: 1),
            "charge": (does: Strike((whom: [Offender], damage: 1, reach: 1, every: 1)), weight: 5),
        },
        remove: ["flee"],
    )"#;
    let wolf = r#"Mind(prey: [Species("strata:cow"), Group("strata:nobody")], behaviors: {
        "hunt": (does: Hunt(whom: [Prey], search: 3), weight: 5),
    })"#;
    let (content, errors) = packed(
        "change",
        &[
            ("mind_changes/cow.ron", change),
            ("minds/strata/zombie.ron", wolf),
        ],
    );
    let unknown = errors
        .iter()
        .filter(|error| error.contains("unknown group"));
    assert_eq!((errors.len(), unknown.count()), (1, 1), "{errors:?}");
    assert_eq!(
        names(&content, "strata:cow"),
        [
            "beg",
            "charge",
            "court",
            "escape",
            "forage",
            "gather",
            "graze",
            "rest",
            "sleep",
            "spread",
            "stay_close",
            "stroll"
        ]
    );
    assert_eq!(names(&content, "strata:zombie"), ["hunt"]);
    let zombie = content
        .entities
        .by_identifier(&"strata:zombie".parse().unwrap());
    let mind = zombie.unwrap().mind.clone().unwrap();
    let cow = content
        .entities
        .key(&"strata:cow".parse().unwrap())
        .unwrap();
    assert!(mind.notices(cow) && !mind.notices_player());
}

#[test]
fn a_mind_removed_leaves_the_species_without_and_says_so() {
    let remove = r#"{"minds": ["strata:cow"]}"#;
    let (content, errors) = packed("remove", &[("remove.ron", remove)]);
    assert!(names(&content, "strata:cow").is_empty());
    assert!(
        content
            .entities
            .by_identifier(&"strata:cow".parse().unwrap())
            .is_some()
    );
    assert_eq!(errors.len(), 1);
    assert!(
        errors[0].contains("cow.ron: unknown mind `strata:cow`"),
        "{errors:?}"
    );
}

#[test]
fn mistakes_are_told_and_cost_no_more_than_themselves() {
    let mind = |behavior: &str| {
        format!("Mind(behaviors: {{\"rest\": (does: Rest(lasts: (1, 2)), weight: 1), {behavior}}})")
    };
    for (behavior, told) in [
        (r#""a": (does: Escape, weight: 0)"#, "behavior `a`: weight"),
        (
            r#""a": (does: Hunt(whom: [], search: 1), weight: 1)"#,
            "names nobody",
        ),
        (
            r#""a": (does: Gather(near: 9, far: 4), weight: 1)"#,
            "the least below the most",
        ),
        (
            r#""a": (does: Eat(blocks: {"strata:hay": "strata:air"}, lasts: 1), weight: 1)"#,
            "unknown block `strata:hay`",
        ),
        (
            r#""a": (does: Wander(range: 900, home: 9), weight: 1)"#,
            "from 0 to 64 blocks",
        ),
        (
            r#""a": (does: Rest(lasts: (3, 2)), weight: 1)"#,
            "times from 0",
        ),
        (
            r#""a": (does: Escape, weight: 1, when: [HealthBelow(3)])"#,
            "share of health",
        ),
        (
            r#""a": (does: Shoot((whom: [Player], projectile: "strata:cow", damage: 1, speed: 9, range: (1, 9), every: 1)), weight: 1)"#,
            "unknown projectile `strata:cow`",
        ),
        (
            r#""a": (does: Bless((whom: [Owner], effect: "strata:joy", seconds: 4, within: 8)), weight: 1, pause: (1, 2))"#,
            "unknown status effect `strata:joy`",
        ),
        (
            r#""a": (does: Taunt((whom: [Foe], within: 8, seconds: 4)), weight: 1)"#,
            "has a pause",
        ),
        (
            r#""a": (does: Fetch((range: 40)), weight: 1)"#,
            "within 32 blocks",
        ),
    ] {
        let (content, errors) = packed("mistakes", &[("minds/strata/cow.ron", &mind(behavior))]);
        assert_eq!(errors.len(), 1, "{errors:?}");
        assert!(errors[0].contains(told), "{told}: {errors:?}");
        assert_eq!(names(&content, "strata:cow"), ["rest"]);
    }
    // A brick nobody knows: the whole file is left out, the mind of the game stays.
    let (content, errors) = packed(
        "unknown",
        &[
            (
                "minds/strata/cow.ron",
                &mind(r#""a": (does: Dance, weight: 1)"#),
            ),
            (
                "mind_changes/x.ron",
                r#"MindChange(minds: ["strata:cow"], remove: ["dance"])"#,
            ),
            ("perception.ron", "Perception(crouched: 3)"),
        ],
    );
    assert!(names(&content, "strata:cow").contains(&"stroll".to_owned()));
    let told = |text: &str| errors.iter().any(|error| error.contains(text));
    assert!(
        told("Dance") && told("no such behavior in mind") && told("crouched"),
        "{errors:?}"
    );
    assert_eq!(content.perception, Perception::default());
}

#[test]
fn a_mind_of_wrong_values_leaves_the_one_below_and_names_are_told_once_where_written() {
    let wrong = r#"Mind(rally: 900, behaviors: {"a": (does: Escape, weight: 1)})"#;
    let shot = r#"MindChange(minds: ["strata:cow"], set: {"a": (does: Shoot((whom: [Player],
        projectile: "strata:cow", damage: 1, speed: 9, range: (1, 9), every: 1)), weight: 1)})"#;
    let twin = r#"Entity(rig: "strata:cow", mind: "strata:cow", size: (0.9, 1.4),
        mob: Some(Mob(health: 10, eyes: 1, walk: 1, run: 2, swim: 1)))"#;
    let (content, errors) = packed(
        "wrong",
        &[
            ("minds/strata/cow.ron", wrong),
            ("mind_changes/shot.ron", shot),
            ("entities/twin.ron", twin),
        ],
    );
    assert_eq!(names(&content, "strata:cow"), names(&content, "other:twin"));
    assert!(names(&content, "strata:cow").contains(&"stroll".to_owned()));
    assert_eq!(errors.len(), 2, "{errors:?}");
    let told = |file: &str, text: &str| {
        (errors.iter()).any(|error| error.contains(file) && error.contains(text))
    };
    assert!(told("cow.ron", "rally") && told("shot.ron", "unknown projectile"));
}

#[test]
fn the_best_wins_but_what_goes_on_is_not_left_for_little() {
    let going = |index, fresh| Some(Going { index, fresh });
    let pick = |scores: [f32; 3], going| choose(scores.into_iter().enumerate(), going);
    assert_eq!(
        pick([10.0, 20.0, 20.0], None),
        Some(1),
        "the first of equals"
    );
    assert_eq!(pick([18.0, 20.0, 0.0], going(0, false)), Some(0));
    assert_eq!(pick([14.0, 20.0, 0.0], going(0, false)), Some(1));
    assert_eq!(
        pick([14.0, 20.0, 0.0], going(0, true)),
        Some(0),
        "just begun"
    );
    assert_eq!(pick([14.0, 80.0, 0.0], going(0, true)), Some(1), "danger");
    assert_eq!(
        pick([0.0, 1.0, 0.0], going(0, true)),
        Some(1),
        "it makes no sense any more"
    );
    assert_eq!(pick([0.0; 3], going(0, false)), None);
}

#[test]
fn sight_depends_on_the_cone_the_light_and_the_posture() {
    let ahead = [0.0, 0.0];
    let at = |degrees: f64| {
        let (sin, cos) = degrees.to_radians().sin_cos();
        DVec3::new(sin * 8.0, 0.0, -cos * 8.0)
    };
    assert!(in_cone(at(59.0), ahead, 120.0) && !in_cone(at(61.0), ahead, 120.0));
    assert!(in_cone(at(-59.0), ahead, 120.0) && !in_cone(at(180.0), ahead, 300.0));
    assert!(in_cone(at(180.0) / 16.0, ahead, 120.0), "against its back");
    for angle in [-170.0, -60.0, 0.0, 45.0, 170.0] {
        let offset = at(angle) + DVec3::Y * 5.0;
        assert!(in_cone(offset, look_angles(offset), 2.0), "{angle}");
    }
    let rules = Perception::default();
    let senses = Senses {
        sight: 20.0,
        dark: 0.5,
        ..Senses::default()
    };
    assert_eq!(rules.sight(&senses, 15.0, false), 20.0);
    assert_eq!(rules.sight(&senses, 0.0, false), 10.0);
    assert_eq!(rules.sight(&senses, 0.0, true), 6.0);
}

#[test]
fn a_shot_meets_who_walks_across() {
    for text in [
        "(lifetime: 5)",
        "(lifetime: 5, gravity: 0.5, drag: 0.2)",
        "(lifetime: 5, gravity: 0)",
    ] {
        let def: ProjectileDef = ron::from_str(text).unwrap();
        let (target, moves) = (DVec3::new(14.0, 1.0, 3.0), DVec3::new(0.0, 0.0, 4.0));
        let mut speed = def.aimed(DVec3::ZERO, target, moves, 24.0).unwrap();
        let (mut at, mut nearest) = (DVec3::ZERO, f64::INFINITY);
        for tick in 0..60 {
            at += speed * TICK;
            speed = def.slowed(speed, TICK);
            nearest = nearest.min(at.distance(target + moves * f64::from(tick + 1) * TICK));
        }
        assert!(nearest < 0.7, "{text}: {nearest}");
        assert!(
            def.aimed(DVec3::ZERO, target * 100.0, moves, 24.0)
                .is_none()
        );
    }
}
