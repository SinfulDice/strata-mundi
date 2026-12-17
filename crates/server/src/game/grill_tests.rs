#![allow(clippy::unwrap_used)]

use super::storage_tests::{item, survival};
use super::tests::{World, wait};
use super::vitals_tests::{give_hand, put_block};
use super::*;

const FIRE: BlockPos = BlockPos::new(8, 64, 5);

/// Baked apples lying around or picked up.
fn baked(w: &World) -> u16 {
    let wanted = item(w, "strata:baked_apple");
    let lying: u16 = (w.game.ecs.drops.iter())
        .filter(|(_, d)| d.stack.item == wanted)
        .map(|(_, d)| d.stack.count)
        .sum();
    lying + w.game.inventory().slots.count(wanted) as u16
}

fn campfire_with_apples(apples: u16) -> World {
    let mut w = survival();
    put_block(&mut w, FIRE, "strata:campfire");
    give_hand(&mut w, "strata:apple", apples);
    w
}

fn lay(w: &mut World) {
    w.game.use_block(&mut w.loader, FIRE);
    wait(w, 2);
}

#[test]
fn a_campfire_cooks_food_laid_on_it_and_lets_it_pop_out() {
    let mut w = campfire_with_apples(5);
    for _ in 0..5 {
        lay(&mut w);
    }
    let on_fire = &w.game.block_entities[&FIRE].container;
    assert_eq!(on_fire.count(item(&w, "strata:apple")), 4, "four places");
    assert_eq!(w.game.inventory().slots.count(item(&w, "strata:apple")), 1);
    wait(&mut w, 400);
    assert_eq!(baked(&w), 0, "slower than a furnace");
    wait(&mut w, 300);
    assert_eq!(baked(&w), 4);
    assert!(!w.game.block_entities.contains_key(&FIRE));
}

#[test]
fn only_what_the_campfire_cooks_is_laid_on_it() {
    let mut w = survival();
    put_block(&mut w, FIRE, "strata:campfire");
    give_hand(&mut w, "strata:stick", 3);
    lay(&mut w);
    assert!(!w.game.block_entities.contains_key(&FIRE));
    put_block(&mut w, FIRE, "strata:unlit_campfire");
    give_hand(&mut w, "strata:apple", 1);
    lay(&mut w);
    assert!(!w.game.block_entities.contains_key(&FIRE));
}

#[test]
fn a_campfire_put_out_lets_go_of_its_food() {
    let mut w = campfire_with_apples(2);
    lay(&mut w);
    lay(&mut w);
    let mut changes = Vec::new();
    let unlit = super::tests::block(&w.content, "strata:unlit_campfire");
    w.game.set_block(&mut w.loader, FIRE, unlit, &mut changes);
    let apple = item(&w, "strata:apple");
    let lying: u16 = (w.game.ecs.drops.iter())
        .filter(|(_, d)| d.stack.item == apple)
        .map(|(_, d)| d.stack.count)
        .sum();
    assert_eq!(lying, 2);
    wait(&mut w, 700);
    assert_eq!(baked(&w), 0);
}

#[test]
fn food_on_a_campfire_keeps_cooking_after_a_reload() {
    let mut w = campfire_with_apples(1);
    lay(&mut w);
    wait(&mut w, 300);
    let saved = w.game.block_entities.clone();
    w.game.set_block_entities(saved);
    wait(&mut w, 320);
    assert_eq!(baked(&w), 1);
}
