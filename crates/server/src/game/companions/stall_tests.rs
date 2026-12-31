//! When one told to attack gives up, and one told to wait stays where it is.

use super::order_tests::{ask, camp, health, pet};
use super::species_tests::tamed;
use crate::game::mob_tests::{body, fill, spawn};
use crate::game::tests::wait;
use glam::DVec3;
use strata_core::companion::Order;

#[test]
fn a_cat_told_to_wait_does_not_leap_on_who_struck_it() {
    let mut w = camp();
    let cat = tamed(&mut w, "strata:wildcat", [8.5, 64.0, 6.5]);
    ask(&mut w, Some(cat), Order::Stay, None);
    wait(&mut w, 20);
    let at = body(&w, cat).position;
    let zombie = spawn(&mut w, "strata:zombie", [8.5, 64.0, 3.5]);
    w.game.order_mob(zombie, true);
    for _ in 0..100 {
        w.game.offend(cat, zombie);
        wait(&mut w, 1);
        let away = body(&w, cat).position.distance(at);
        assert!(away < 0.3, "{away}");
    }
    assert_eq!(health(&w, zombie), 20.0);
}

#[test]
fn one_that_strikes_beside_another_is_not_taken_for_stuck() {
    for phase in 0..5 {
        strikes_beside_another(phase);
    }
}

fn strikes_beside_another(phase: u32) {
    let mut w = camp();
    wait(&mut w, phase);
    let tortoise = tamed(&mut w, "strata:giant_tortoise", [8.5, 64.0, 5.5]);
    let wolf = pet(&mut w, 3.5);
    ask(&mut w, Some(wolf), Order::StandBack, None);
    let cow = spawn(&mut w, "strata:cow", [8.5, 64.0, 3.8]);
    w.game.order_mob(cow, true);
    ask(&mut w, Some(tortoise), Order::Attack, Some(cow));
    for _ in 0..240 {
        w.game.ecs.healths.get_mut(cow).unwrap().current = 10.0;
        // It does not give way under the blows.
        let there = w.game.ecs.bodies.get_mut(cow).unwrap();
        (there.position, there.velocity) = (DVec3::new(8.5, 64.0, 3.8), DVec3::ZERO);
        wait(&mut w, 1);
        // The wolf always has the last blow.
        w.game.offend(cow, wolf);
        assert_eq!(w.game.rearing(tortoise).unwrap().target, Some(cow));
    }
}

#[test]
fn it_gives_up_one_that_walks_to_and_fro_behind_a_window() {
    let mut w = camp();
    let wolf = pet(&mut w, 8.5);
    fill(&mut w, [1, 64, 1], [15, 66, 5], "strata:glass");
    fill(&mut w, [2, 64, 2], [14, 65, 4], "strata:air");
    let cow = spawn(&mut w, "strata:cow", [4.5, 64.0, 3.5]);
    w.game.order_mob(cow, true);
    ask(&mut w, Some(wolf), Order::Attack, Some(cow));
    let (mut least, mut most) = (f64::MAX, f64::MIN);
    for tick in 0..600 {
        let x = if tick / 50 % 2 == 0 { 4.5 } else { 12.5 };
        w.game.ecs.bodies.get_mut(cow).unwrap().position = DVec3::new(x, 64.0, 3.5);
        wait(&mut w, 1);
        if w.game.rearing(wolf).unwrap().target.is_none() {
            assert!(tick > 200, "it tries for a while: {tick}");
            assert!(most - least > 3.0, "it ran along: {least} {most}");
            return;
        }
        let x = body(&w, wolf).position.x;
        (least, most) = (least.min(x), most.max(x));
    }
    panic!("it never gives up");
}
