//! The skeleton of the pack: it shoots from afar, and fears the sun.

use super::super::super::bag_tests::total;
use super::super::super::mind_tests::minded;
use super::super::super::mob_tests::{body, fill, spawn};
use super::super::super::tests::{World, wait};
use super::super::super::vitals_tests::{health, place_body, set_health};
use super::*;
use strata_protocol::ServerMessage;

const PLAYER: DVec3 = DVec3::new(8.5, 64.0, 2.5);

/// At night, the player in front of a skeleton `away` blocks to the south.
fn met(away: f64) -> (World, Entity) {
    let mut w = minded(PLAYER.to_array());
    w.game.daylight = 0.0;
    let skeleton = spawn(&mut w, "strata:skeleton", [8.5, 64.0, 2.5 + away]);
    (w, skeleton)
}

fn acts(w: &mut World, of: Entity) -> Vec<EntityAction> {
    let messages = w.game.take_messages().into_iter();
    let own = messages.filter_map(|message| match message {
        ServerMessage::EntityActed { id, action } if id == of.net() => Some(action),
        _ => None,
    });
    own.collect()
}

/// Keeps the player alive for `ticks`; the blows they took.
fn hits(w: &mut World, ticks: u32) -> u32 {
    let mut hits = 0;
    for _ in 0..ticks {
        set_health(w, 20.0);
        wait(w, 1);
        hits += u32::from(health(w) < 20.0);
    }
    hits
}

#[test]
fn it_draws_then_shoots_who_it_sees() {
    let (mut w, skeleton) = met(9.0);
    assert!(hits(&mut w, 500) >= 2);
    let acts = acts(&mut w, skeleton);
    let first: Vec<_> = acts.iter().take(2).collect();
    assert_eq!(first, [&EntityAction::Draw, &EntityAction::Attack]);
}

#[test]
fn it_steps_back_from_who_comes_near() {
    let (mut w, skeleton) = met(3.0);
    hits(&mut w, 160);
    let away = body(&w, skeleton).position.distance(PLAYER);
    assert!(away > 6.0, "{away}");
}

#[test]
fn no_arrow_is_wasted_on_a_wall_nor_on_a_window() {
    for wall in ["strata:stone", "strata:glass"] {
        let (mut w, _) = met(9.0);
        fill(&mut w, [5, 64, 0], [12, 68, 5], wall);
        fill(&mut w, [6, 64, 1], [11, 67, 4], "strata:air");
        let mut flew = 0;
        for _ in 0..300 {
            wait(&mut w, 1);
            flew = flew.max(w.game.ecs.projectiles.len());
        }
        assert_eq!((flew, health(&w)), (0, 20.0), "{wall}");
    }
}

#[test]
fn a_runner_is_missed_more_often_than_who_stands() {
    let (mut w, _) = met(12.0);
    let stood = hits(&mut w, 2400);
    let (mut w, _) = met(12.0);
    let mut hit = 0;
    for tick in 0..2400 {
        // To and fro, half a second each way.
        let way = if (tick / 10) % 2 == 0 { 1.0 } else { -1.0 };
        let player = w.game.player;
        let body = w.game.ecs.bodies.get_mut(player).unwrap();
        body.position.x += way * 0.28;
        body.velocity = DVec3::X * way * 5.6;
        hit += hits(&mut w, 1);
    }
    assert!(hit * 2 < stood, "{hit} against {stood}");

    assert!(stood > 8, "{stood}");
}

#[test]
fn its_arrows_are_nobody_s() {
    let (mut w, skeleton) = met(9.0);
    fill(&mut w, [4, 64, -2], [12, 68, -2], "strata:stone");
    // The player steps aside from each arrow, which ends in the wall.
    for _ in 0..200 {
        if w.game.ecs.projectiles.len() > 0 {
            place_body(&mut w, PLAYER + DVec3::new(3.0, 0.0, -2.5));
            w.game.remove_mob(skeleton);
        }
        wait(&mut w, 1);
    }
    assert_eq!(total(&w, "strata:arrow"), 0);
    assert_eq!(w.game.ecs.projectiles.len(), 0);
}

#[test]
fn the_sun_sends_it_to_the_shade_even_in_a_fight() {
    let mut w = minded(PLAYER.to_array());
    fill(&mut w, [14, 67, 14], [18, 67, 18], "strata:stone");
    let skeleton = spawn(&mut w, "strata:skeleton", [8.5, 64.0, 9.5]);
    hits(&mut w, 260);
    let at = body(&w, skeleton).position;
    assert!(at.x > 13.5 && at.z > 13.5, "{at}");
}

#[test]
fn a_window_between_them_does_not_freeze_it() {
    let (mut w, skeleton) = met(9.0);
    fill(&mut w, [4, 64, 6], [12, 68, 6], "strata:glass");
    let start = body(&w, skeleton).position;
    let mut farthest: f64 = 0.0;
    let mut hit = 0;
    for _ in 0..600 {
        hit += hits(&mut w, 1);
        farthest = farthest.max(body(&w, skeleton).position.distance(start));
    }
    assert!(farthest > 3.0 && hit > 0, "{farthest} {hit}");
}

#[test]
fn it_only_looks_along_its_arrow_when_a_shot_is_due() {
    let (mut w, _) = met(9.0);
    let (mut thoughts, mut plan) = (Thoughts::default(), Plan::default());
    w.game.tick = 100;
    thoughts.next_blow = 101;
    assert!(!w.game.is_due(&thoughts, &plan));
    thoughts.next_blow = 100;
    assert!(w.game.is_due(&thoughts, &plan));
    plan.swing = Some((101, w.game.player));
    assert!(!w.game.is_due(&thoughts, &plan), "still drawing");
}
