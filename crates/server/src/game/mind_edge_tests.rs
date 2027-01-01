//! What goes wrong when creatures are many, in a corner, or among themselves.

#![allow(clippy::unwrap_used)]

use super::mind_tests::{awaken, give_mind, minded, thoughts};
use super::mob_tests::{body, field_with, fill, spawn};
use super::projectiles::Launch;
use super::tests::{World, wait};
use super::vitals_tests::place_body;
use super::*;
use std::sync::Arc;
use strata_core::content::Content;
use strata_core::coords::ColumnPos;
use strata_core::mind::Mind;

/// Changes the mind of the species `name`.
pub(super) fn edit_mind(content: &mut Content, name: &str, edit: impl Fn(&mut Mind)) {
    let name = name.parse().unwrap();
    for (_, id, entity) in content.entities.iter_mut() {
        if *id == name {
            edit(Arc::make_mut(entity.mind.as_mut().unwrap()));
        }
    }
}

fn shoot(w: &mut World, by: Entity, from: DVec3, velocity: DVec3) {
    let kind = (w.content.entities).key(&"strata:arrow".parse().unwrap());
    let launch = Launch {
        kind: kind.unwrap(),
        by,
        from,
        velocity,
        damage: 3.0,
        power: 1.0,
        item: None,
    };
    w.game.launch(launch).unwrap();
}

#[test]
fn in_lava_above_a_cave_it_leaves_by_the_bank() {
    let mut w = minded([-12.5, 64.0, -12.5]);
    fill(&mut w, [6, 63, 6], [10, 63, 10], "strata:lava");
    fill(&mut w, [6, 60, 6], [10, 61, 10], "strata:air");
    let zombie = spawn(&mut w, "strata:zombie", [8.5, 63.2, 8.5]);
    w.game.ecs.healths.get_mut(zombie).unwrap().current = 1000.0;
    wait(&mut w, 300);
    let feet = body(&w, zombie).position;
    assert!(feet.y >= 64.0, "still at {feet}");
}

#[test]
fn without_a_look_left_it_learns_nothing_new() {
    let mut w = minded([8.5, 64.0, -10.5]);
    let zombies: Vec<Entity> = (0..300)
        .map(|index| {
            let (x, z) = (f64::from(index % 20), f64::from(index / 20));
            spawn(&mut w, "strata:zombie", [x * 0.8, 64.0, z * 0.4])
        })
        .collect();
    wait(&mut w, 20);
    fill(&mut w, [-16, 64, -5], [31, 72, -5], "strata:stone");
    wait(&mut w, 8);
    let hidden = DVec3::new(-10.5, 64.0, -14.5);
    let player = w.game.player;
    for _ in 0..12 {
        place_body(&mut w, hidden);
        wait(&mut w, 1);
        let told = |&&mob: &&Entity| {
            let known = thoughts(&w, mob).of(player);
            known.is_some_and(|known| known.at.distance(hidden) < 1.0)
        };
        assert_eq!(zombies.iter().filter(told).count(), 0);
    }
}

#[test]
fn a_crowd_of_its_own_does_not_make_it_forget_the_player() {
    let mut w = field_with(|content| {
        edit_mind(content, "strata:zombie", |mind| {
            let follow = "(does: Follow(whom: [Kin], near: 2, far: 20), weight: 5)";
            let follow = ron::from_str(follow).unwrap();
            mind.behaviors.push(("follow".to_owned(), follow));
        });
    });
    w = awaken(w, [8.5, 64.0, -8.5]);
    let zombie = spawn(&mut w, "strata:zombie", [8.5, 64.0, 8.5]);
    for index in 0..14 {
        let x = 2.5 + f64::from(index);
        spawn(&mut w, "strata:zombie", [x, 64.0, 4.5]);
    }
    for _ in 0..60 {
        wait(&mut w, 1);
        place_body(&mut w, DVec3::new(8.5, 64.0, -8.5));
        w.game.ecs.healths.get_mut(w.game.player).unwrap().current = 20.0;
    }
    assert!(thoughts(&w, zombie).of(w.game.player).is_some());
}

#[test]
fn a_stray_arrow_of_its_own_kin_is_forgiven_unless_its_mind_feuds() {
    for feuds in [false, true] {
        let mut w = field_with(|content| {
            edit_mind(content, "strata:zombie", |mind| mind.feuds = feuds);
        });
        w = awaken(w, [-12.5, 64.0, -12.5]);
        let archer = spawn(&mut w, "strata:zombie", [8.5, 64.0, 12.5]);
        let struck = spawn(&mut w, "strata:zombie", [8.5, 64.0, 6.5]);
        let from = DVec3::new(8.5, 65.0, 11.5);
        shoot(&mut w, archer, from, DVec3::new(0.0, 0.0, -30.0));
        wait(&mut w, 10);
        let health = w.game.ecs.healths.get(struck).unwrap();
        assert!(health.current < health.max);
        assert_eq!(thoughts(&w, struck).offence.is_some(), feuds);
    }
}

#[test]
fn a_shot_given_up_does_not_go_off_later() {
    let shot = r#"(does: Shoot((whom: [Enemies], projectile: "strata:arrow", damage: 3,
        speed: 24, range: (1, 16), every: 5, windup: 1)), weight: 60)"#;
    let mut w = field_with(|content| give_mind(content, "strata:cow", &[shot]));
    w = awaken(w, [8.5, 64.0, 2.5]);
    spawn(&mut w, "strata:cow", [8.5, 64.0, 9.5]);
    wait(&mut w, 10);
    let flying = |w: &World| w.game.ecs.projectiles.len();
    w.game.set_mode(GameMode::Creative);
    wait(&mut w, 6);
    w.game.set_mode(GameMode::Survival);
    wait(&mut w, 40);
    assert_eq!(flying(&w), 0, "its bow was lowered");
}

#[test]
fn arrows_stop_in_dummies_and_those_of_the_player_are_theirs() {
    let mut w = minded([8.5, 64.0, 2.5]);
    w.game.thinking = false;
    let (player, content) = (w.game.player, &w.content);
    let kind = (content.entities).key(&"strata:training_dummy".parse().unwrap());
    let at = DVec3::new(8.5, 64.0, 6.5);
    let dummy = w.game.spawn_dummy(kind.unwrap(), at, 0.0).unwrap();
    let cow = spawn(&mut w, "strata:cow", [8.5, 64.0, 9.5]);
    let from = DVec3::new(8.5, 65.0, 3.5);
    shoot(&mut w, player, from, DVec3::Z * 30.0);
    wait(&mut w, 10);
    assert_eq!(w.game.ecs.dummies.get(dummy).unwrap().dealt, 3.0);
    assert_eq!(w.game.ecs.mobs.get(cow).unwrap().struck, None);
    shoot(&mut w, player, from + DVec3::Z * 4.0, DVec3::Z * 30.0);
    wait(&mut w, 10);
    assert!(w.game.ecs.mobs.get(cow).unwrap().struck.is_some());
}

#[test]
fn nobody_attacks_before_the_world_is_on_the_screen() {
    let mut w = minded([8.5, 64.0, 7.0]);
    w.game.arriving = true;
    spawn(&mut w, "strata:zombie", [8.5, 64.0, 8.5]);
    let column = ColumnPos { x: 1, z: 0 };
    w.loader.forget_sent(column);
    let health = |w: &World| w.game.ecs.healths.get(w.game.player).unwrap().current;
    wait(&mut w, 100);
    assert_eq!(health(&w), 20.0);
    let stone = w.loader.column(column).unwrap().clone();
    w.loader.insert(stone);
    wait(&mut w, 50);
    assert_eq!(health(&w), 20.0, "a moment more");
    wait(&mut w, 60);
    assert!(health(&w) < 20.0);
}
