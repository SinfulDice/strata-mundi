//! What some companions do for their owner: healing, drawing foes, bringing things back.

use super::order_tests::{ask, camp_with, health, pet};
use crate::ecs::Entity;
use crate::game::mind_tests::give_mind;
use crate::game::mob_tests::{body, fill, spawn};
use crate::game::mobs::raise_tests::{dropped, item};
use crate::game::tests::{World, wait};
use crate::game::vitals_tests::place_body;
use glam::DVec3;
use strata_core::companion::Order;
use strata_core::content::Content;
use strata_core::inventory::ItemStack;

const HEEL: &str = "(does: Follow(whom: [Owner], near: 2.5, far: 6, run: true), weight: 40)";
const HEAL: &str = r#"(does: Bless((whom: [Owner], effect: "strata:healing", seconds: 4, within: 8)), weight: 50, pause: (1, 1))"#;
const TAUNT: &str =
    "(does: Taunt((whom: [Foe], within: 10, seconds: 6)), weight: 60, pause: (8, 8))";
const FETCH: &str = "(does: Fetch((range: 12, run: true)), weight: 45, pause: (1, 1))";

fn with(behaviors: &'static [&'static str]) -> impl FnOnce(&mut Content) {
    move |content| give_mind(content, "strata:wolf", behaviors)
}

fn hurt_owner(w: &mut World) {
    let player = w.game.player;
    w.game.ecs.healths.get_mut(player).unwrap().current = 5.0;
}

#[test]
fn a_healer_heals_its_owner_and_two_no_more_than_one() {
    let healed = |healers: u32| {
        let mut w = camp_with(with(&[HEEL, HEAL]));
        for x in 0..healers {
            pet(&mut w, 7.5 + f64::from(x));
        }
        hurt_owner(&mut w);
        wait(&mut w, 200);
        health(&w, w.game.player) - 5.0
    };
    let (none, one, two) = (healed(0), healed(1), healed(2));
    assert!(one >= none + 5.0, "{one} instead of {none}");
    assert!((two - one).abs() <= 1.5, "{two} instead of {one}");
}

#[test]
fn a_healer_does_nothing_for_an_owner_in_good_health() {
    let mut w = camp_with(with(&[HEEL, HEAL]));
    pet(&mut w, 7.5);
    wait(&mut w, 100);
    let effects = w.game.ecs.effects.get(w.game.player).unwrap();
    assert!(effects.0.is_empty());
}

#[test]
fn a_protector_draws_on_itself_who_fights_its_owner() {
    let struck = |mind: &'static [&'static str]| {
        let mut w = camp_with(with(mind));
        pet(&mut w, 7.5);
        let zombie = spawn(&mut w, "strata:zombie", [8.5, 64.0, 11.5]);
        w.game.settled_from = 0;
        let player = w.game.player;
        w.game.offend(zombie, player);
        wait(&mut w, 100);
        health(&w, player)
    };
    assert!(struck(&[HEEL]) < 20.0);
    assert_eq!(struck(&[HEEL, TAUNT]), 20.0);
}

pub(super) fn carried(w: &World, name: &str) -> u32 {
    w.game.inventory().slots.count(item(w, name))
}

pub(super) fn put(w: &mut World, name: &str, at: [f64; 3]) {
    let stack = ItemStack::new(item(w, name), 3, &w.game.rules);
    w.game.spawn_drop(stack, DVec3::from(at), DVec3::ZERO);
}

#[test]
fn a_helper_brings_back_what_lies_around_but_for_what_was_thrown() {
    let mut w = camp_with(with(&[HEEL, FETCH]));
    pet(&mut w, 8.5);
    put(&mut w, "strata:coal", [14.5, 64.0, 8.5]);
    let stick = ItemStack::new(item(&w, "strata:stick"), 1, &w.game.rules);
    w.game.throw_all([stick]);
    place_body(&mut w, DVec3::new(8.5, 64.0, 12.5));
    for _ in 0..300 {
        wait(&mut w, 1);
        let all = carried(&w, "strata:coal") + u32::from(dropped(&w, "strata:coal"));
        assert_eq!(all, 3, "neither lost nor made twice");
    }
    assert_eq!(carried(&w, "strata:coal"), 3);
    assert_eq!(
        (carried(&w, "strata:stick"), dropped(&w, "strata:stick")),
        (0, 1)
    );
}

#[test]
fn a_helper_leaves_things_to_an_owner_with_no_room_and_when_told_to_wait() {
    for full in [true, false] {
        let mut w = camp_with(with(&[HEEL, FETCH, "(does: Sit, weight: 85)"]));
        let wolf = pet(&mut w, 8.5);
        match full {
            true => {
                let stick = ItemStack::new(item(&w, "strata:stick"), 64, &w.game.rules);
                w.game.with_inventory(
                    |inventory, rules| {
                        while inventory.give(stick.clone(), rules).is_none() {}
                    },
                );
            }
            false => ask(&mut w, Some(wolf), Order::Stay, None),
        }
        put(&mut w, "strata:coal", [14.5, 64.0, 8.5]);
        wait(&mut w, 200);
        let at = w.game.ecs.drops.iter().next().unwrap().1.body.position;
        assert!(at.distance(DVec3::new(14.5, 64.0, 8.5)) < 0.5, "{at}");
    }
}

/// Runs until the helper carries something.
pub(super) fn picks_up(w: &mut World) {
    let carries = |w: &World| {
        w.game
            .ecs
            .drops
            .iter()
            .any(|(_, drop)| drop.carrier.is_some())
    };
    for _ in 0..200 {
        if carries(w) {
            return;
        }
        wait(w, 1);
    }
    panic!("nothing picked up");
}

#[test]
fn what_it_carries_falls_when_it_is_gone() {
    let mut w = camp_with(with(&[HEEL, FETCH]));
    let wolf = pet(&mut w, 8.5);
    put(&mut w, "strata:coal", [18.5, 64.0, 8.5]);
    picks_up(&mut w);
    let from: Entity = wolf;
    let at = body(&w, from).position;
    w.game.remove_mob(wolf);
    wait(&mut w, 40);
    assert_eq!(dropped(&w, "strata:coal"), 3);
    let drop = w.game.ecs.drops.iter().next().unwrap().1;
    assert!(drop.carrier.is_none() && drop.body.position.distance(at) < 2.0);
}

#[test]
fn what_it_carries_falls_when_a_leash_pulls_it() {
    let mut w = camp_with(with(&[HEEL, FETCH]));
    let wolf = pet(&mut w, 8.5);
    put(&mut w, "strata:coal", [18.5, 64.0, 8.5]);
    picks_up(&mut w);
    w.game.hold_mind(wolf);
    let mut drops = w.game.ecs.drops.iter();
    assert!(drops.all(|(_, drop)| drop.carrier.is_none()));
}

#[test]
fn a_thing_out_of_reach_does_not_keep_it_from_the_others() {
    let mut w = camp_with(with(&[HEEL, FETCH]));
    pet(&mut w, 8.5);
    fill(&mut w, [11, 64, 7], [13, 66, 9], "strata:glass");
    fill(&mut w, [12, 64, 8], [12, 65, 8], "strata:air");
    put(&mut w, "strata:coal", [12.5, 64.0, 8.5]);
    put(&mut w, "strata:stick", [2.5, 64.0, 8.5]);
    wait(&mut w, 400);
    assert_eq!(carried(&w, "strata:stick"), 3);
    assert_eq!(dropped(&w, "strata:coal"), 3);
}
