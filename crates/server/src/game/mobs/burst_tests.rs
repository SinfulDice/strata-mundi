//! The puffball of the pack: it swells near its prey, and there are ways to stop it.

use crate::ecs::Entity;
use crate::game::mind_tests::{doing, minded};
use crate::game::mob_tests::{body, fill, spawn, state};
use crate::game::tests::{World, wait};
use crate::game::vitals_tests::{health, place_body, set_health};
use crate::game::*;
use strata_core::survival::engine;
use strata_protocol::EntityAction;

const AT: [f64; 3] = [8.5, 64.0, 10.5];

fn beside() -> (World, Entity) {
    let mut w = minded([8.5, 64.0, 8.5]);
    let puffball = spawn(&mut w, "strata:puffball", AT);
    (w, puffball)
}

fn is_there(w: &World, mob: Entity) -> bool {
    w.game.ecs.mobs.get(mob).is_some()
}

/// Waits until it is gone; the ticks it took, and what was told.
fn until_gone(w: &mut World, mob: Entity, most: u32) -> (Option<u32>, Vec<ServerMessage>) {
    let mut told = Vec::new();
    for tick in 0..most {
        wait(w, 1);
        told.extend(w.game.take_messages());
        if !is_there(w, mob) {
            return (Some(tick), told);
        }
    }
    (None, told)
}

fn swellings(told: &[ServerMessage]) -> usize {
    (told.iter())
        .filter(|message| {
            let ServerMessage::EntityActed { action, .. } = message else {
                return false;
            };
            *action == EntityAction::Swell
        })
        .count()
}

#[test]
fn it_swells_in_sight_and_hearing_for_two_seconds_then_bursts() {
    let (mut w, puffball) = beside();
    let mut sizes: Vec<f32> = Vec::new();
    let (when, told) = until_gone(&mut w, puffball, 80);
    for message in &told {
        if let ServerMessage::EntityPosed { scale, .. } = message {
            sizes.push(*scale);
        }
    }
    assert!((38..60).contains(&when.unwrap()), "{when:?}");
    assert!(swellings(&told) >= 4, "{}", swellings(&told));
    assert!(sizes.windows(2).all(|pair| pair[0] < pair[1]) && sizes.len() > 8);
    assert!(sizes.last().is_some_and(|&size| size > 1.5), "{sizes:?}");
    assert!((told.iter()).any(|message| matches!(message, ServerMessage::Exploded { .. })));
    let lost = 20.0 - health(&w);
    assert!((4.0..14.0).contains(&lost), "{lost}");
}

#[test]
fn walking_away_a_wall_or_death_let_the_air_out() {
    let (mut w, puffball) = beside();
    wait(&mut w, 25);
    assert!(state(&w, puffball).fuse.is_swelling());
    place_body(&mut w, DVec3::new(8.5, 64.0, 2.5));
    wait(&mut w, 25);
    assert!(is_there(&w, puffball) && !state(&w, puffball).fuse.is_swelling());

    let (mut w, puffball) = beside();
    wait(&mut w, 25);
    fill(&mut w, [2, 64, 9], [14, 67, 9], "strata:glass");
    wait(&mut w, 60);
    assert!(is_there(&w, puffball), "seen through the pane, but safe");
    assert_eq!(w.game.ecs.drops.len(), 0);

    let (mut w, puffball) = beside();
    wait(&mut w, 25);
    w.game.hurt(puffball, &engine("attack"), 100.0);
    w.game.settle_mob(puffball);
    wait(&mut w, 40);
    assert_eq!(health(&w), 20.0, "killed in time, it does not burst");
}

#[test]
fn water_puts_it_out() {
    let (mut w, puffball) = beside();
    wait(&mut w, 25);
    let at = body(&w, puffball).position.floor().as_ivec3();
    fill(
        &mut w,
        [at.x, at.y, at.z],
        [at.x, at.y, at.z],
        "strata:water",
    );
    let (when, _) = until_gone(&mut w, puffball, 60);
    assert_eq!(when, None);
    assert_eq!(health(&w), 20.0);
}

#[test]
fn one_sets_off_the_others_and_hurts_the_other_monsters() {
    let (mut w, first) = beside();
    // Too far to swell by itself.
    let second = spawn(&mut w, "strata:puffball", [8.5, 64.0, 14.0]);
    w.game.order_mob(second, true);
    let zombie = spawn(&mut w, "strata:zombie", [10.5, 64.0, 11.0]);
    w.game.order_mob(zombie, true);
    set_health(&mut w, 20.0);
    let (one, _) = until_gone(&mut w, first, 80);
    assert!(one.is_some() && is_there(&w, second));
    let hurt = w.game.ecs.healths.get(zombie).map(|health| health.current);
    assert!(hurt.is_none_or(|health| health < 20.0));
    let (two, _) = until_gone(&mut w, second, 60);
    assert!(two.is_some_and(|ticks| ticks >= 30), "time to run: {two:?}");
}

#[test]
fn a_blow_sends_it_flying_when_it_is_full_of_air() {
    let flight = |swollen: bool| {
        let (mut w, puffball) = beside();
        if swollen {
            wait(&mut w, 25);
        }
        w.game.mob_struck(puffball, DVec3::Z * 0.1);
        body(&w, puffball).velocity.z
    };
    assert!(flight(true) > flight(false) * 2.0);
}

#[test]
fn the_world_may_keep_its_blocks_and_it_comes_back_flat() {
    let (mut w, puffball) = beside();
    w.game.set_creatures_change_blocks(false);
    let ground = w.loader.changes.count();
    assert!(until_gone(&mut w, puffball, 80).0.is_some());
    assert_eq!(w.loader.changes.count(), ground);

    let (mut w, puffball) = beside();
    wait(&mut w, 25);
    assert_eq!(doing(&w, puffball), "swell");
    let (_, saved) = w.game.saved_mob(puffball).unwrap();
    w.game.remove_mob(puffball);
    let back = w.game.wake_mob(&saved).unwrap();
    assert!(!state(&w, back).fuse.is_swelling());
    assert!(until_gone(&mut w, back, 80).0.is_some(), "and starts again");
}
