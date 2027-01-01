//! The giant bat of the pack: it hangs from ceilings, dives, and never gets stuck.

use crate::ecs::Entity;
use crate::game::mind_tests::{doing, minded, thoughts};
use crate::game::mob_path_tests::{arrival, go};
use crate::game::mob_tests::{body, fill, spawn, state};
use crate::game::tests::{World, wait};
use crate::game::vitals_tests::{health, place_body, set_health};
use crate::game::*;
use strata_core::mind::Noise;
use strata_protocol::{EntityAction, Posture};

/// A cave of 24 by 24 under a roof 7 high, the player at `player`.
fn cave(player: [f64; 3]) -> World {
    let mut w = minded(player);
    w.game.daylight = 0.0;
    fill(&mut w, [-10, 64, -10], [15, 73, 15], "strata:stone");
    fill(&mut w, [-9, 64, -9], [14, 70, 14], "strata:air");
    w
}

fn hangs(w: &World, bat: Entity) -> bool {
    state(w, bat).posture == Posture::Hanging
}

/// Until it hangs; the ticks it took.
fn until_hung(w: &mut World, bat: Entity, most: u32) -> Option<u32> {
    (0..most).find(|_| {
        wait(w, 1);
        hangs(w, bat)
    })
}

#[test]
fn alone_it_hangs_from_the_ceiling_and_sleeps_there() {
    let mut w = cave([200.5, 64.0, 200.5]);
    let bat = spawn(&mut w, "strata:giant_bat", [2.5, 64.0, 2.5]);
    assert!(until_hung(&mut w, bat, 900).is_some());
    let top = body(&w, bat).aabb().max.y;
    assert!((top - 71.0).abs() < 0.1, "{top}");
    wait(&mut w, 60);
    assert!(hangs(&w, bat) && thoughts(&w, bat).asleep.is_some());
    assert!(state(&w, bat).dormant, "costs nothing");
    // Its ceiling goes.
    let cell = body(&w, bat).position.floor().as_ivec3();
    fill(
        &mut w,
        [cell.x, 71, cell.z],
        [cell.x, 71, cell.z],
        "strata:air",
    );
    wait(&mut w, 60);
    let left = cell != body(&w, bat).position.floor().as_ivec3();
    assert!(!hangs(&w, bat) || left);
}

#[test]
fn it_screeches_then_dives_and_climbs_away_and_a_step_aside_saves() {
    let hunt = |dodges: bool| {
        let mut w = cave([2.5, 64.0, 2.5]);
        let bat = spawn(&mut w, "strata:giant_bat", [2.5, 68.0, 9.5]);
        let (mut screeches, mut blows, mut aside) = (0, 0, None);
        for tick in 0..400 {
            set_health(&mut w, 20.0);
            wait(&mut w, 1);
            blows += u32::from(health(&w) < 20.0);
            for message in w.game.take_messages() {
                if let ServerMessage::EntityActed { action, .. } = message {
                    screeches += u32::from(action == EntityAction::Draw);
                    if action == EntityAction::Attack && dodges {
                        aside = Some(tick + 2);
                    }
                }
            }
            if aside == Some(tick) {
                let x = if body(&w, w.game.player).position.x > 0.0 {
                    -2.5
                } else {
                    4.5
                };
                place_body(&mut w, DVec3::new(x, 64.0, 2.5));
            }
        }
        assert!(w.game.ecs.mobs.get(bat).is_some());
        (screeches, blows)
    };
    let (screeches, blows) = hunt(false);
    assert!(screeches >= 3 && blows >= 2, "{screeches} {blows}");
    assert!(
        blows <= screeches,
        "one blow a dive: {blows} for {screeches}"
    );
    assert_eq!(hunt(true).1, 0, "straight on, past who steps aside");
}

#[test]
fn it_finds_its_way_through_a_winding_tunnel() {
    let mut w = minded([200.5, 64.0, 200.5]);
    fill(&mut w, [-8, 64, -8], [14, 72, 14], "strata:stone");
    // One block wide, round two corners, then up a shaft.
    for (from, to) in [
        ([-7, 65, -7], [10, 65, -7]),
        ([10, 65, -7], [10, 65, 6]),
        ([-2, 65, 6], [10, 65, 6]),
        ([-2, 65, 6], [-2, 70, 6]),
        ([-2, 70, 6], [-2, 70, 12]),
    ] {
        fill(&mut w, from, to, "strata:air");
    }
    let bat = spawn(&mut w, "strata:giant_bat", [-6.5, 65.0, -6.5]);
    w.game.order_mob(bat, true);
    go(&mut w, bat, [-1.5, 70.2, 11.5]);
    arrival(&mut w, bat, 400);
    let at = body(&w, bat).position;
    assert!(at.distance(DVec3::new(-1.5, 70.2, 11.5)) < 1.6, "{at}");
}

#[test]
fn hunting_among_pillars_it_never_stays_stuck() {
    let mut w = cave([2.5, 64.0, 2.5]);
    for (x, z) in [(-1, 5), (2, 6), (5, 5), (-4, 1), (7, 1), (0, -2), (5, -2)] {
        fill(&mut w, [x, 64, z], [x, 70, z], "strata:stone");
    }
    fill(&mut w, [-9, 66, 8], [14, 70, 8], "strata:stone");
    let bat = spawn(&mut w, "strata:giant_bat", [2.5, 68.0, 11.5]);
    let (mut still, mut longest, mut blows) = (0, 0, 0);
    let mut before = body(&w, bat).position;
    for tick in 0..1200 {
        if tick % 20 == 0 {
            let (at, player) = (DVec3::new(2.5, 64.0, 2.5), w.game.player);
            w.game.make_noise(Noise::Run, at, player);
        }
        set_health(&mut w, 20.0);
        wait(&mut w, 1);
        blows += u32::from(health(&w) < 20.0);
        let at = body(&w, bat).position;
        still = if at.distance(before) < 0.01 && !hangs(&w, bat) {
            still + 1
        } else {
            0
        };
        (longest, before) = (longest.max(still), at);
    }
    assert!(blows > 0, "it got through; now {}", doing(&w, bat));
    assert!(longest < 100, "{longest} ticks still");
}

#[test]
fn saved_hanging_it_comes_back_and_hangs_again() {
    let mut w = cave([200.5, 64.0, 200.5]);
    let bat = spawn(&mut w, "strata:giant_bat", [2.5, 64.0, 2.5]);
    until_hung(&mut w, bat, 900).unwrap();
    let at = body(&w, bat).position;
    let (_, saved) = w.game.saved_mob(bat).unwrap();
    w.game.remove_mob(bat);
    let back = w.game.wake_mob(&saved).unwrap();
    assert!(body(&w, back).position.distance(at) < 1e-6);
    assert!(until_hung(&mut w, back, 900).is_some());
}

#[test]
fn a_place_taken_on_the_ceiling_is_left_to_who_hangs_there() {
    let mut w = cave([200.5, 64.0, 200.5]);
    let first = spawn(&mut w, "strata:giant_bat", [2.5, 64.0, 2.5]);
    assert!(until_hung(&mut w, first, 900).is_some());
    let taken = body(&w, first).position;
    // Right under it, where it would look first.
    let second = spawn(&mut w, "strata:giant_bat", [taken.x, 65.0, taken.z]);
    let chosen = (0..900).find_map(|_| {
        wait(&mut w, 1);
        let moves = thoughts(&w, second).moves.as_ref();
        moves.and_then(|doing| doing.plan.place)
    });
    let aside = chosen.unwrap().distance(taken);
    assert!(aside > 0.5, "{aside}");
    assert!(until_hung(&mut w, second, 900).is_some());
    assert!(hangs(&w, first));
}

#[test]
fn two_that_look_at_once_do_not_choose_the_same_place() {
    let mut w = cave([200.5, 64.0, 200.5]);
    let bats = [64.0, 65.2].map(|y| spawn(&mut w, "strata:giant_bat", [2.5, y, 2.5]));
    let going = |w: &World, bat| {
        let moves = thoughts(w, bat).moves.as_ref();
        moves.and_then(|doing| doing.plan.place)
    };
    let mut both = 0;
    for _ in 0..900 {
        wait(&mut w, 1);
        if let (Some(one), Some(other)) = (going(&w, bats[0]), going(&w, bats[1])) {
            both += 1;
            assert!(one.distance(other) > 0.5, "{one} {other}");
        }
    }
    assert!(both > 0);
}
