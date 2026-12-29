//! Taking an owner, following, staying, and fighting for them.

use super::raise_tests::{give, ranch, rearing, tend};
use crate::ecs::Entity;
use crate::game::GameMode;
use crate::game::mob_tests::{body, field, spawn, state};
use crate::game::tests::{World, wait};
use crate::game::vitals_tests::place_body;
use glam::DVec3;

const MEAT: &str = "strata:mutton";

/// The player in the middle of the field, a wolf beside them, fed.
fn camp() -> (World, Entity) {
    let mut w = ranch(field());
    place_body(&mut w, DVec3::new(8.5, 64.0, 8.5));
    let wolf = spawn(&mut w, "strata:wolf", [8.5, 64.0, 6.5]);
    (w, wolf)
}

fn tamed() -> (World, Entity) {
    let (mut w, wolf) = camp();
    w.game.give_owner(wolf);
    (w, wolf)
}

fn walk_to(w: &mut World, at: [f64; 3]) {
    place_body(w, DVec3::from(at));
}

fn apart(w: &World, one: Entity) -> f64 {
    body(w, one)
        .position
        .distance(body(w, w.game.player).position)
}

fn left(w: &World) -> u16 {
    w.game.held_stack_count().unwrap_or(0)
}

#[test]
fn meals_from_the_hand_win_a_wolf_over_within_the_bounds_of_its_species() {
    let mut seen = std::collections::BTreeSet::new();
    let (mut w, _) = camp();
    w.game.thinking = false;
    for _ in 0..12 {
        let wolf = spawn(&mut w, "strata:wolf", [8.5, 64.0, 7.0]);
        give(&mut w, "strata:fern", 10);
        assert!(!tend(&mut w, wolf), "not what it eats");
        give(&mut w, MEAT, 10);
        let mut meals = 0;
        while !w.game.is_tame(wolf) {
            assert!(tend(&mut w, wolf));
            meals += 1;
            assert!(state(&w, wolf).is_kept(), "fed, it stays");
        }
        assert!((3..=6).contains(&meals));
        assert_eq!(left(&w), 10 - meals);
        assert_eq!(rearing(&w, wolf).loves_until, 0, "a meal for trust only");
        seen.insert(meals);
        w.game.remove_mob(wolf);
    }
    assert!(seen.len() > 1, "each has its own number");
}

#[test]
fn a_dog_is_won_over_sooner_even_with_cooked_meat_and_bites_who_its_owner_fights() {
    let (mut w, wolf) = camp();
    w.game.remove_mob(wolf);
    let dog = spawn(&mut w, "strata:dog", [8.5, 64.0, 7.0]);
    give(&mut w, "strata:cooked_mutton", 10);
    let meals = (1..=3).find(|_| tend(&mut w, dog) && w.game.is_tame(dog));
    assert!(meals.is_some(), "three meals at most");
    let zombie = spawn(&mut w, "strata:zombie", [8.5, 64.0, 13.5]);
    let before = w.game.ecs.healths.get(zombie).unwrap().current;
    let bitten = (0..200).any(|_| {
        wait(&mut w, 1);
        let health = w.game.ecs.healths.get(zombie);
        health.is_none_or(|health| health.current < before)
    });
    assert!(bitten);
}

#[test]
fn it_follows_its_owner_and_stays_where_told() {
    let (mut w, wolf) = tamed();
    walk_to(&mut w, [22.5, 64.0, 22.5]);
    wait(&mut w, 240);
    assert!(apart(&w, wolf) < 8.0, "{}", apart(&w, wolf));
    let near = body(&w, wolf).position;
    walk_to(&mut w, [near.x, 64.0, near.z + 1.5]);
    assert!(tend(&mut w, wolf), "with an empty hand");
    let seat = body(&w, wolf).position;
    walk_to(&mut w, [8.5, 64.0, 8.5]);
    wait(&mut w, 200);
    assert_eq!(state(&w, wolf).posture, strata_protocol::Posture::Sitting);
    assert!(body(&w, wolf).position.distance(seat) < 1.0);
    walk_to(&mut w, [seat.x, 64.0, seat.z + 1.5]);
    assert!(tend(&mut w, wolf));
    walk_to(&mut w, [8.5, 64.0, 8.5]);
    wait(&mut w, 240);
    assert!(apart(&w, wolf) < 8.0);
}

#[test]
fn it_bites_who_strikes_its_owner_and_who_they_strike() {
    for owner_begins in [false, true] {
        let (mut w, wolf) = tamed();
        let zombie = spawn(&mut w, "strata:zombie", [14.5, 64.0, 8.5]);
        w.game.monsters = false;
        w.game.set_mode(GameMode::Creative);
        wait(&mut w, 60);
        let health = |w: &World| w.game.ecs.healths.get(zombie).map_or(0.0, |h| h.current);
        assert_eq!(health(&w), 20.0, "it does not begin");
        let player = w.game.player;
        match owner_begins {
            true => w.game.offend(zombie, player),
            false => w.game.offend(player, zombie),
        }
        wait(&mut w, 200);
        assert!(health(&w) < 20.0);
        assert!(w.game.ecs.mobs.get(wolf).is_some());
    }
}

#[test]
fn pets_forgive_their_owner_and_are_no_prey_no_threat_and_no_foes() {
    let (mut w, wolf) = tamed();
    let player = w.game.player;
    let other = spawn(&mut w, "strata:wolf", [10.5, 64.0, 6.5]);
    w.game.give_owner(other);
    let sheep = spawn(&mut w, "strata:sheep", [6.5, 64.0, 10.5]);
    for pet in [wolf, other] {
        w.game.ecs.mobs.get_mut(pet).unwrap().sated_until = 0;
    }
    w.game.offend(wolf, player);
    wait(&mut w, 600);
    let health = |w: &World, one| w.game.ecs.healths.get(one).unwrap().current;
    assert_eq!(health(&w, sheep), 8.0);
    assert_eq!((health(&w, wolf), health(&w, other)), (16.0, 16.0));
    assert_eq!(health(&w, player), 20.0);
    assert_ne!(crate::game::mind_tests::doing(&w, sheep), "flee");
}

#[test]
fn striking_a_wild_wolf_does_not_turn_the_tame_ones_against_their_owner() {
    let (mut w, pet) = tamed();
    let player = w.game.player;
    let wild = spawn(&mut w, "strata:wolf", [12.5, 64.0, 6.5]);
    w.game.offend(wild, player);
    assert!(w.game.is_wronged_by(wild, player));
    assert!(!w.game.is_wronged_by(pet, player));
    assert!(w.game.is_foe_of(pet, wild));
}

#[test]
fn two_tame_wolves_have_a_tame_pup() {
    let (mut w, wolf) = tamed();
    w.game.thinking = false;
    let mate = spawn(&mut w, "strata:wolf", [9.5, 64.0, 6.5]);
    w.game.give_owner(mate);
    give(&mut w, MEAT, 5);
    assert!(tend(&mut w, wolf) && tend(&mut w, mate));
    assert_eq!(left(&w), 3);
    wait(&mut w, 25);
    let pups: Vec<Entity> = (w.game.ecs.mobs.iter())
        .filter(|(_, mob)| mob.rearing.is_young())
        .map(|(entity, _)| entity)
        .collect();
    assert_eq!(pups.len(), 1);
    assert!(w.game.is_tame(pups[0]));
}
