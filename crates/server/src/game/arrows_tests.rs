use super::super::archery::tests::{archer, shoot};
use super::super::bag_tests::{stack, total};
use super::super::mob_tests::fill;
use super::super::tests::{World, wait};
use super::super::vitals_tests::place_body;
use super::super::*;
use glam::DVec3;

const FULL: u32 = 22;

/// One arrow planted in a wall, ten blocks from the player.
fn planted() -> World {
    let mut w = archer(1);
    fill(&mut w, [0, 64, 13], [16, 70, 13], "strata:stone");
    shoot(&mut w, FULL).unwrap();
    wait(&mut w, 30);
    let (_, flown) = w.game.ecs.projectiles.iter().next().unwrap();
    assert!(flown.left.is_some());
    w
}

/// Arrows flying or planted that are worth one, and all the others.
fn everywhere(w: &World) -> u32 {
    let flown = (w.game.ecs.projectiles.iter()).filter(|(_, flown)| flown.item.is_some());
    total(w, "strata:arrow") + flown.count() as u32
}

fn next_to_it(w: &mut World) {
    place_body(w, DVec3::new(8.5, 64.0, 12.3));
}

#[test]
fn a_planted_one_is_taken_back_once() {
    let mut w = planted();
    assert_eq!(total(&w, "strata:arrow"), 0);
    next_to_it(&mut w);
    wait(&mut w, 20);
    assert_eq!(total(&w, "strata:arrow"), 1);
    assert_eq!(w.game.ecs.projectiles.len(), 0);
}

#[test]
fn a_full_inventory_leaves_it_in_the_wall() {
    let mut w = planted();
    let dirt = stack(&w, "strata:dirt", 64);
    w.game.with_inventory(|inventory, _| {
        for slot in inventory.slots.slots.iter_mut().filter(|s| s.is_none()) {
            *slot = Some(dirt.clone());
        }
    });
    next_to_it(&mut w);
    wait(&mut w, 40);
    assert_eq!(w.game.ecs.projectiles.len(), 1);
    assert_eq!(everywhere(&w), 1);
}

#[test]
fn it_falls_with_its_block() {
    let mut w = planted();
    fill(&mut w, [0, 64, 13], [16, 70, 13], "strata:air");
    wait(&mut w, 5);
    assert_eq!(w.game.ecs.projectiles.len(), 0);
    assert_eq!(total(&w, "strata:arrow"), 1, "on the ground");
}

#[test]
fn it_lasts_as_long_as_an_item_would() {
    let mut w = planted();
    w.game.item_lifetime = Some(5);
    let (_, flown) = w.game.ecs.projectiles.iter().next().unwrap();
    let usual = w.game.rules.dropped_item_entity().unwrap().1.lifetime;
    let left = flown.left.unwrap();
    assert!(left > usual * 20 - 60 && left <= usual * 20, "{left}");
    let mut w = archer(1);
    w.game.item_lifetime = Some(5);
    fill(&mut w, [0, 64, 13], [16, 70, 13], "strata:stone");
    shoot(&mut w, FULL).unwrap();
    wait(&mut w, 80);
    assert_eq!(everywhere(&w), 1);
    wait(&mut w, 60);
    assert_eq!(everywhere(&w), 0);
}

#[test]
fn those_of_creative_are_nobody_s() {
    let mut w = archer(0);
    w.game.set_mode(GameMode::Creative);
    fill(&mut w, [0, 64, 13], [16, 70, 13], "strata:stone");
    shoot(&mut w, FULL).unwrap();
    wait(&mut w, 30);
    w.game.set_mode(GameMode::Survival);
    next_to_it(&mut w);
    wait(&mut w, 20);
    assert_eq!(total(&w, "strata:arrow"), 0);
    wait(&mut w, 100);
    assert_eq!(w.game.ecs.projectiles.len(), 0);
}

#[test]
fn out_of_the_loaded_world_none_is_lost() {
    let mut w = archer(1);
    w.game.set_look([std::f32::consts::PI, 0.3]);
    shoot(&mut w, FULL).unwrap();
    for _ in 0..200 {
        assert_eq!(everywhere(&w), 1);
        wait(&mut w, 1);
    }
}

#[test]
fn too_many_make_the_oldest_fall() {
    let mut w = planted();
    let model = w.game.saved_flights().remove(0);
    let old = SavedFlight {
        left: Some(3000),
        ..model
    };
    w.game.restore_flights(vec![old; 260]);
    assert_eq!(w.game.ecs.projectiles.len(), 256);
    assert_eq!(everywhere(&w), 261);
}

#[test]
fn flying_or_planted_it_is_saved_as_it_is() {
    let mut w = planted();
    let mut air = archer(1);
    shoot(&mut air, FULL).unwrap();
    wait(&mut air, 2);
    let mut saved = w.game.saved_flights();
    saved.extend(air.game.saved_flights());
    assert_eq!(saved.len(), 2);
    assert!(saved[0].left.is_some() && saved[1].left.is_none());
    let mut back = archer(0);
    back.game.restore_flights(saved.clone());
    assert_eq!(back.game.saved_flights(), saved);
    w.game.restore_flights(Vec::new());
    assert_eq!(everywhere(&w), 1);
}
