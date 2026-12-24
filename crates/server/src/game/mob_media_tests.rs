//! Creatures in water and in the air.

#![allow(clippy::unwrap_used)]

use super::mob_tests::{EAST, body, field, fill, spawn, state, want};
use super::tests::{World, wait};
use super::*;
use crate::ecs::MoveIntent;
use glam::DVec2;
use strata_protocol::Posture;

fn pool(w: &mut World) {
    fill(w, [0, 58, 0], [12, 63, 12], "strata:water");
}

#[test]
fn in_water_a_cow_floats_a_zombie_walks_on_the_bottom_and_a_fish_goes_where_it_wants() {
    let mut w = field();
    pool(&mut w);
    let cow = spawn(&mut w, "strata:cow", [3.5, 59.0, 3.5]);
    let zombie = spawn(&mut w, "strata:zombie", [6.5, 62.0, 6.5]);
    let fish = spawn(&mut w, "test:fish", [9.5, 60.0, 9.5]);
    wait(&mut w, 200);
    let height = body(&w, cow).position.y;
    for _ in 0..40 {
        wait(&mut w, 1);
        assert_eq!(state(&w, cow).posture, Posture::Swimming);
        let moved = body(&w, cow).position.y - height;
        assert!(moved.abs() < 0.01, "it lies still on the water: {moved}");
    }
    assert!((body(&w, zombie).position.y - 58.0).abs() < 1e-6);
    let still = body(&w, fish).position;
    assert!(still.distance(DVec3::new(9.5, 60.0, 9.5)) < 1e-6, "{still}");
    let up_west = MoveIntent {
        heading: DVec2::NEG_X,
        rise: 1.0,
        ..EAST
    };
    want(&mut w, fish, up_west);
    wait(&mut w, 60);
    let top = body(&w, fish).aabb().max.y;
    assert!(body(&w, fish).position.x < 4.0);
    assert!((63.0..64.1).contains(&top), "it stays in the water: {top}");
    want(&mut w, fish, MoveIntent { rise: -0.5, ..EAST });
    wait(&mut w, 30);
    assert!(body(&w, fish).position.y < 62.0);
    // To the bank, and out.
    want(
        &mut w,
        cow,
        MoveIntent {
            heading: DVec2::NEG_X,
            ..EAST
        },
    );
    wait(&mut w, 100);
    assert!(body(&w, cow).position.y >= 64.0 && body(&w, cow).position.x < 0.0);
}

/// Of any size, the body in the water and the eyes out: it never drowns.
#[test]
fn a_swimmer_is_mostly_under_water_and_breathes() {
    let mut w = field();
    pool(&mut w);
    // What is above the water in the end, blocks being full up to 7/8 there.
    const SURFACE: f64 = 63.875;
    for scale in [1.0, 0.5, 0.25] {
        let cow = spawn(&mut w, "strata:cow", [3.5, 59.0, 6.5]);
        w.game.resize_mob(cow, scale);
        wait(&mut w, 200);
        for heading in [DVec2::ZERO, DVec2::X] {
            want(&mut w, cow, MoveIntent { heading, ..EAST });
            wait(&mut w, 20);
            for _ in 0..40 {
                wait(&mut w, 1);
                let body = body(&w, cow);
                let under = (SURFACE - body.position.y) / body.stature.height;
                assert!((0.7..0.85).contains(&under), "{scale}: {under}");
                assert!(body.eyes().y > SURFACE);
            }
        }
        wait(&mut w, 400);
        assert_eq!(w.game.ecs.healths.get(cow).unwrap().current, 10.0);
        assert_eq!(state(&w, cow).breathless, 0);
        w.game.ecs.despawn(cow);
    }
}

#[test]
fn a_current_carries_it_away() {
    let mut w = field();
    for level in 1..=7 {
        let name = format!("strata:water__{level}");
        fill(&mut w, [level, 63, 3], [level, 63, 5], &name);
    }
    let cow = spawn(&mut w, "strata:cow", [2.0, 63.0, 4.5]);
    wait(&mut w, 60);
    let x = body(&w, cow).position.x;
    assert!(x > 3.0, "{x}");
}

#[test]
fn a_flyer_takes_off_hovers_lands_and_leaves_the_water() {
    let mut w = field();
    let bat = spawn(&mut w, "test:bat", [8.5, 64.0, 8.5]);
    wait(&mut w, 5);
    assert!(!body(&w, bat).flying);
    let up = MoveIntent {
        rise: 1.0,
        ..MoveIntent::default()
    };
    want(&mut w, bat, up);
    wait(&mut w, 20);
    let height = body(&w, bat).position.y;
    assert!(body(&w, bat).flying && height > 67.0, "{height}");
    assert_eq!(state(&w, bat).posture, Posture::Airborne);
    want(&mut w, bat, EAST);
    wait(&mut w, 10);
    let level = body(&w, bat).position;
    wait(&mut w, 10);
    let on = body(&w, bat).position;
    assert!((on.y - level.y).abs() < 0.01 && on.x > level.x + 2.0);
    let down = MoveIntent {
        rise: -1.0,
        ..MoveIntent::default()
    };
    want(&mut w, bat, down);
    wait(&mut w, 60);
    assert!(!body(&w, bat).flying && body(&w, bat).on_ground);
    assert_eq!(w.game.ecs.healths.get(bat).unwrap().current, 10.0);

    pool(&mut w);
    let soaked = spawn(&mut w, "test:bat", [3.5, 60.0, 3.5]);
    wait(&mut w, 40);
    assert!(body(&w, soaked).position.y > 63.5, "out of the water");
}

#[test]
fn deep_water_gives_no_breath_between_two_of_its_blocks() {
    let mut w = field();
    fill(&mut w, [6, 58, 6], [10, 63, 10], "strata:water");
    let cow = spawn(&mut w, "strata:cow", [8.5, 60.0, 8.5]);
    // Its eyes in the top of a block of water, under more of it.
    let body = w.game.ecs.bodies.get_mut(cow).unwrap();
    body.position.y = 60.95 - body.stature.eyes;
    assert!(w.game.surroundings(cow, &w.loader).underwater);
}
