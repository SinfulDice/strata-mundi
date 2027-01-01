//! Weaknesses, resistances, strength at home, and what the player learns of them.

#![allow(clippy::unwrap_used)]

use crate::ecs::Entity;
use crate::game::minds::Blow;
use crate::game::mob_tests::{body, field_with, fill, spawn, state};
use crate::game::tests::{World, wait};
use crate::game::*;
use std::sync::Arc;
use strata_core::id::Identifier;
use strata_core::nature::{Home, Insight, Nature, Trait};
use strata_protocol::Answer;

fn id(name: &str) -> Identifier {
    name.parse().unwrap()
}

fn field(home: Home) -> World {
    field_with(|content| {
        let cow = content.entities.key(&id("strata:cow")).unwrap();
        for (kind, _, species) in content.entities.iter_mut() {
            if kind == cow {
                species.nature = Some(Arc::new(Nature {
                    elements: [(id("strata:fire"), 1.5), (id("strata:water"), 0.0)].into(),
                    kinds: [(id("strata:arrow"), 0.5)].into(),
                    home: Some(home.clone()),
                    ..Nature::default()
                }));
            }
        }
    })
}

fn bite(w: &mut World, by: Entity, target: Entity) -> f32 {
    w.game.ecs.healths.get_mut(target).unwrap().invulnerable = 0;
    w.game.land_blow(Blow {
        target,
        by,
        from: DVec3::ZERO,
        kind: &id("strata:attack"),
        damage: 2.0,
        push: 0.0,
    })
}

#[test]
fn each_harm_takes_the_share_the_species_gives_it() {
    let mut w = field(Home::default());
    let cow = spawn(&mut w, "strata:cow", [8.5, 64.0, 8.5]);
    let mut hurt = |kind: &str| {
        w.game.ecs.healths.get_mut(cow).unwrap().invulnerable = 0;
        w.game.hurt(cow, &id(kind), 2.0)
    };
    assert_eq!(hurt("strata:lava"), 3.0);
    assert_eq!(hurt("strata:attack"), 2.0);
    assert_eq!(hurt("strata:arrow"), 1.0);
    assert_eq!(hurt("strata:drowning"), 0.0, "nothing of it hurts");
}

#[test]
fn a_creature_hits_harder_where_it_lives() {
    let woods = Home {
        biomes: [id("strata:taiga")].into(),
        damage: 1.5,
        ..Home::default()
    };
    for (biome, dealt) in [("strata:taiga", 3.0), ("strata:desert", 2.0)] {
        let mut w = field(woods.clone());
        w.game.set_biomes(vec![id(biome)]);
        let by = spawn(&mut w, "strata:cow", [8.5, 64.0, 8.5]);
        let target = spawn(&mut w, "strata:cow", [5.5, 64.0, 5.5]);
        wait(&mut w, 2);
        assert_eq!(bite(&mut w, by, target), dealt, "{biome}");
    }
}

#[test]
fn a_swimmer_is_at_home_in_the_water_only() {
    let mut w = field(Home {
        water: true,
        damage: 1.5,
        ..Home::default()
    });
    fill(&mut w, [0, 63, 0], [6, 63, 15], "strata:water");
    let by = spawn(&mut w, "strata:cow", [3.5, 63.0, 8.5]);
    let target = spawn(&mut w, "strata:cow", [12.5, 64.0, 8.5]);
    wait(&mut w, 2);
    assert!(state(&w, by).at_home && !state(&w, target).at_home);
    assert_eq!(bite(&mut w, by, target), 3.0);
    assert_eq!(bite(&mut w, target, by), 2.0);
    let ashore = DVec3::new(10.5, 64.0, 8.5);
    w.game.ecs.bodies.get_mut(by).unwrap().position = ashore;
    wait(&mut w, 41);
    assert!(!state(&w, by).at_home, "{}", body(&w, by).position);
    assert_eq!(bite(&mut w, by, target), 2.0);
}

#[test]
fn the_prowler_and_the_bat_are_stronger_in_their_caves() {
    let mut w = field_with(|_| {});
    fill(&mut w, [0, 70, 0], [15, 78, 15], "strata:stone");
    for name in ["strata:cave_prowler", "strata:giant_bat"] {
        let inside = spawn(&mut w, name, [8.5, 64.0, 8.5]);
        wait(&mut w, 2);
        assert!(
            (w.game.strength_at_home(inside) - 1.2).abs() < 1e-6,
            "{name}"
        );
        w.game.remove_mob(inside);
    }
    fill(&mut w, [0, 70, 0], [15, 78, 15], "strata:air");
    let outside = spawn(&mut w, "strata:cave_prowler", [8.5, 64.0, 8.5]);
    wait(&mut w, 2);
    assert_eq!(w.game.strength_at_home(outside), 1.0);
}

#[test]
fn striking_tells_once_what_a_species_fears_and_it_is_kept() {
    let mut w = field(Home::default());
    let cow = spawn(&mut w, "strata:cow", [8.5, 64.0, 8.5]);
    w.game.set_mode(GameMode::Survival);
    w.game.take_messages();
    assert_eq!(
        w.game.learn_nature(cow, &id("strata:attack")),
        Answer::Ordinary
    );
    assert_eq!(w.game.learn_nature(cow, &id("strata:fire")), Answer::Weak);
    assert_eq!(w.game.learn_nature(cow, &id("strata:lava")), Answer::Weak);
    assert_eq!(
        w.game.learn_nature(cow, &id("strata:arrow")),
        Answer::Resists
    );
    let told: Vec<String> = (w.game.take_messages().into_iter())
        .filter_map(|message| match message {
            ServerMessage::Notice(told) => Some(told.key),
            _ => None,
        })
        .collect();
    assert_eq!(told, ["insight-weak", "insight-resists"]);

    let saved = w.game.saved_progress();
    let text = ron::to_string(&saved).unwrap();
    w.game.restore_progress(ron::from_str(&text).unwrap());
    let insight = |about| Insight {
        species: id("strata:cow"),
        about,
    };
    let known = [
        insight(Trait::Element(id("strata:fire"))),
        insight(Trait::Kind(id("strata:arrow"))),
    ];
    assert_eq!(w.game.saved_progress().insights, known.into());
}
