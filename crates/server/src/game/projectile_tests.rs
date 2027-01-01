//! What is thrown, and who throws it.

#![allow(clippy::unwrap_used)]

use super::mind_tests::{awaken, give_mind, minded};
use super::mob_tests::{body, field_with, fill, spawn};
use super::projectiles::Launch;
use super::tests::{World, wait};
use super::*;

const ARCHER: [&str; 2] = [
    "(does: KeepAway(whom: [Enemies], least: 6, most: 12), weight: 60)",
    r#"(does: Shoot((whom: [Enemies], projectile: "strata:arrow", damage: 3, speed: 24,
        range: (3, 16), every: 1.5, windup: 0.5)), weight: 60)"#,
];

fn shoot(w: &mut World, from: [f64; 3], velocity: [f64; 3]) -> Entity {
    let kind = w
        .content
        .entities
        .key(&"strata:arrow".parse().unwrap())
        .unwrap();
    let by = spawn(w, "strata:cow", [-14.5, 64.0, 14.5]);
    w.game.thinking = false;
    let launch = Launch {
        kind,
        by,
        from: DVec3::from(from),
        velocity: DVec3::from(velocity),
        damage: 5.0,
        power: 1.0,
        item: None,
    };
    w.game.launch(launch).unwrap()
}

#[test]
fn it_hurts_the_first_body_on_its_way_and_is_gone() {
    let mut w = minded([8.5, 64.0, 2.5]);
    let cow = spawn(&mut w, "strata:cow", [8.5, 64.0, 6.5]);
    let arrow = shoot(&mut w, [8.5, 65.0, 12.5], [0.0, 0.0, -40.0]);
    wait(&mut w, 10);
    let health = |entity| w.game.ecs.healths.get(entity).unwrap();
    assert_eq!(health(cow).max - health(cow).current, 5.0);
    assert_eq!(health(w.game.player).current, 20.0);
    assert!(w.game.ecs.projectiles.get(arrow).is_none());
    assert!(body(&w, cow).position.z < 6.45, "pushed");
    let messages = w.game.take_messages();
    let gone = ServerMessage::EntityRemoved(arrow.net());
    assert!(messages.contains(&gone));
}

#[test]
fn it_stays_in_the_wall_it_hits_for_a_while_and_falls_with_the_block() {
    for breaks in [false, true] {
        let mut w = minded([-12.5, 64.0, -12.5]);
        fill(&mut w, [0, 64, 4], [16, 67, 4], "strata:stone");
        let arrow = shoot(&mut w, [8.5, 65.5, 9.5], [0.0, 0.0, -30.0]);
        wait(&mut w, 20);
        let planted = w.game.ecs.projectiles.get(arrow).unwrap();
        assert!((planted.at.z - 5.0).abs() < 0.01, "{}", planted.at);
        if breaks {
            fill(&mut w, [0, 64, 4], [16, 67, 4], "strata:air");
            wait(&mut w, 2);
        } else {
            wait(&mut w, 60);
            assert!(w.game.ecs.projectiles.get(arrow).is_some());
            wait(&mut w, 60);
        }
        assert!(w.game.ecs.projectiles.get(arrow).is_none());
    }
}

#[test]
fn it_never_flies_for_ever() {
    let mut w = minded([-12.5, 64.0, -12.5]);
    // Out of the loaded world, and up in the sky.
    let away = shoot(&mut w, [8.5, 80.0, 8.5], [60.0, 0.0, 0.0]);
    let up = shoot(&mut w, [8.5, 80.0, 8.5], [0.0, 60.0, 0.0]);
    wait(&mut w, 30);
    assert!(w.game.ecs.projectiles.get(away).is_none());
    wait(&mut w, 260);
    assert!(w.game.ecs.projectiles.get(up).is_none());
}

#[test]
fn an_archer_keeps_its_distance_and_hits_who_stands_or_walks_across() {
    for pace in [0.0, 0.12] {
        let mut w = field_with(|content| give_mind(content, "strata:cow", &ARCHER));
        w = awaken(w, [2.5, 64.0, 4.5]);
        let archer = spawn(&mut w, "strata:cow", [8.5, 64.0, 9.5]);
        let player = w.game.player;
        let (mut hits, mut way, mut x) = (0, 1.0, 2.5);
        for _ in 0..300 {
            let before = w.game.ecs.healths.get(player).unwrap().current;
            if !(0.0..16.0).contains(&x) {
                way = -way;
            }
            x += way * pace;
            let feet = DVec3::new(x, 64.0, 4.5);
            let body = w.game.ecs.bodies.get_mut(player).unwrap();
            (body.position, body.velocity) = (feet, DVec3::X * way * pace * 20.0);
            body.on_ground = true;
            wait(&mut w, 1);
            let health = w.game.ecs.healths.get_mut(player).unwrap();
            hits += u32::from(health.current < before);
            health.current = 20.0;
        }
        let feet = w.game.player_body().unwrap().position;
        let away = body(&w, archer).position.distance(feet);
        assert!(away > 5.0, "{away}");
        assert!(hits >= 5, "{hits} hits at {pace}");
    }
}

#[test]
fn on_an_edge_it_holds_to_the_block_it_hit_and_no_other() {
    // Upwards at the very top of a side, and sidewards at its very end.
    for (from, velocity) in [
        ([8.5, 66.98, 12.0], [0.0, 0.2, -30.0]),
        ([8.98, 66.5, 12.0], [0.1, 0.2, -30.0]),
    ] {
        let mut w = minded([-12.5, 64.0, -12.5]);
        fill(&mut w, [8, 64, 8], [8, 66, 8], "strata:stone");
        let arrow = shoot(&mut w, from, velocity);
        wait(&mut w, 30);
        let planted = w.game.ecs.projectiles.get(arrow).unwrap();
        assert_eq!(planted.at.floor(), DVec3::new(8.0, 66.0, 8.0));
        fill(&mut w, [8, 66, 8], [8, 66, 8], "strata:air");
        wait(&mut w, 2);
        assert!(w.game.ecs.projectiles.get(arrow).is_none());
    }
}
