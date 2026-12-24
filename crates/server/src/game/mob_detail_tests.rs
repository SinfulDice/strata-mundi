//! Creatures far from the player cost less, and nothing is lost by it.

#![allow(clippy::unwrap_used)]

use super::mob_path_tests::go;
use super::mob_tests::{body, field, fill, spawn, state};
use super::tests::{World, wait};
use super::*;
use crate::ecs::{MoveIntent, Travel};
use glam::DVec2;

/// The player hovers `away` blocks west of (0, 90, 8).
fn watched_from(w: &mut World, away: f64) {
    w.game.teleport([-away, 90.0, 8.5]);
    wait(w, 1);
}

#[test]
fn detail_falls_with_the_distance_without_flickering_at_the_limit() {
    let mut w = field();
    w.game.set_creature_distance(32);
    let cow = spawn(&mut w, "strata:cow", [0.5, 64.0, 8.5]);
    let mut at = |away: f64| {
        watched_from(&mut w, away);
        state(&w, cow).detail
    };
    assert_eq!(at(10.0), Detail::Full);
    assert_eq!(at(34.0), Detail::Full, "within the margin");
    assert_eq!(at(40.0), Detail::Simple);
    assert_eq!(at(33.0), Detail::Simple);
    assert_eq!(at(31.0), Detail::Full);
    assert_eq!(at(80.0), Detail::Asleep);
    assert_eq!(at(60.0), Detail::Simple);
}

#[test]
fn each_thinks_in_turn_and_less_often_far_away() {
    let mut w = field();
    w.game.set_creature_distance(32);
    let herd = |w: &mut World| -> usize {
        (0..20)
            .map(|_| {
                wait(w, 1);
                w.game.thinkers().len()
            })
            .sum()
    };
    for index in 0..20 {
        spawn(&mut w, "strata:cow", [f64::from(index) + 0.5, 64.0, 8.5]);
    }
    watched_from(&mut w, 5.0);
    assert_eq!(herd(&mut w), 200);
    watched_from(&mut w, 38.0);
    assert_eq!(herd(&mut w), 40);
    assert_eq!(w.game.thinkers().len(), 2, "spread over the ticks");
    watched_from(&mut w, 90.0);
    assert_eq!(herd(&mut w), 0);
}

#[test]
fn far_away_it_walks_the_same_and_asleep_it_waits_for_the_player() {
    let mut w = field();
    w.game.set_creature_distance(16);
    let travelled = |w: &mut World, away: f64| {
        let cow = spawn(w, "strata:cow", [0.5, 64.0, 8.5]);
        watched_from(w, away);
        go(w, cow, [14.5, 64.0, 8.5]);
        wait(w, 60);
        (cow, body(w, cow).position.x)
    };
    let (near, close) = travelled(&mut w, 0.0);
    w.game.remove_mob(near);
    let (_, far) = travelled(&mut w, 25.0);
    assert!((close - far).abs() < 1e-9 && close > 4.0, "{close} {far}");
    let (cow, asleep) = travelled(&mut w, 60.0);
    assert!(asleep == 0.5 && state(&w, cow).dormant);
    watched_from(&mut w, 0.0);
    wait(&mut w, 60);
    assert_eq!(w.game.mob_travel(cow), Travel::Going);
    assert!(body(&w, cow).position.x > 4.0);
}

#[test]
fn at_rest_it_costs_nothing_until_something_stirs_it() {
    let mut w = field();
    let cow = spawn(&mut w, "strata:cow", [8.5, 64.0, 8.5]);
    let rests = |w: &mut World| {
        wait(w, 40);
        state(w, cow).dormant
    };
    assert!(rests(&mut w));
    // The ground goes from under it.
    fill(&mut w, [8, 62, 8], [8, 63, 8], "strata:air");
    wait(&mut w, 10);
    assert!(body(&w, cow).position.y < 63.0);
    assert!(rests(&mut w));
    fill(&mut w, [8, 62, 8], [8, 62, 8], "strata:lava");
    wait(&mut w, 15);
    let health = |w: &World| w.game.ecs.healths.get(cow).unwrap().current;
    assert!(health(&w) < 10.0, "it burns");
    fill(&mut w, [8, 62, 8], [8, 63, 8], "strata:stone");
    w.game.ecs.bodies.get_mut(cow).unwrap().position.y = 64.0;
    w.game.ecs.effects.insert(cow, Default::default());
    assert!(rests(&mut w));
    // A push, then a wish.
    let from = body(&w, cow).position;
    w.game.mob_struck(cow, DVec3::X * 0.4);
    wait(&mut w, 10);
    assert!(body(&w, cow).position.x > from.x + 0.3);
    assert!(rests(&mut w));
    let west = MoveIntent {
        heading: DVec2::NEG_X,
        ..MoveIntent::default()
    };
    w.game.ecs.intents.insert(cow, west);
    wait(&mut w, 10);
    assert!(!state(&w, cow).dormant);
}

#[test]
fn what_comes_over_one_at_rest_hurts_it_even_without_moving_it() {
    // Fire where it stands; sand, that leaves it no way out.
    for (name, from, to) in [
        ("strata:fire", [8, 64, 8], [8, 64, 8]),
        ("strata:stone", [6, 64, 6], [10, 67, 10]),
    ] {
        let mut w = field();
        let cow = spawn(&mut w, "strata:cow", [8.5, 64.0, 8.5]);
        wait(&mut w, 40);
        assert!(state(&w, cow).dormant);
        fill(&mut w, from, to, name);
        wait(&mut w, 40);
        let hurt = (w.game.ecs.healths.get(cow)).is_none_or(|health| health.current < 10.0);
        assert!(hurt, "{name}");
    }
}
