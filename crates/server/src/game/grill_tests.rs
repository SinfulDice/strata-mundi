#![allow(clippy::unwrap_used)]

use super::storage_tests::{item, survival};
use super::tests::{World, wait};
use super::vitals_tests::{give_hand, put_block};
use super::*;
use strata_core::inventory::{DataValue, ItemStack};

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
    w.game.use_block(&mut w.loader, FIRE, [8; 3]);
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

/// A campfire holding `pieces` on its first places, saved by a pack whose grills had
/// `places`.
fn saved_with_more_places(w: &mut World, places: usize, pieces: &[&str]) {
    let mut entity = BlockEntity {
        container: strata_core::inventory::Container::new(places),
        ..BlockEntity::default()
    };
    for (slot, name) in entity.container.slots.iter_mut().zip(pieces) {
        *slot = Some(ItemStack::new(item(w, name), 1, &w.game.rules));
    }
    let key = "strata:grill_progress".parse().unwrap();
    let ticks = vec![DataValue::Int(0); places];
    entity.data.set(key, DataValue::List(ticks));
    let mut saved = BlockEntities::default();
    saved.insert(FIRE, entity);
    w.game.set_block_entities(saved);
}

fn lying(w: &World, name: &str) -> u16 {
    let wanted = item(w, name);
    (w.game.ecs.drops.iter())
        .filter(|(_, d)| d.stack.item == wanted)
        .map(|(_, d)| d.stack.count)
        .sum()
}

#[test]
fn a_grill_saved_with_more_places_than_its_pack_gives_lets_go_of_the_rest() {
    let mut w = campfire_with_apples(1);
    let mut pieces = ["strata:apple"; 5];
    pieces[2] = "strata:brown_mushroom";
    saved_with_more_places(&mut w, 7, &pieces);
    lay(&mut w);
    let on_fire = &w.game.block_entities[&FIRE].container;
    assert_eq!(on_fire.len(), 4);
    assert_eq!(on_fire.count(item(&w, "strata:apple")), 3);
    assert_eq!(lying(&w, "strata:apple"), 1, "the pieces beyond pop out");
    assert_eq!(w.game.inventory().slots.count(item(&w, "strata:apple")), 1);
    wait(&mut w, 1);
    assert_eq!(w.game.block_entities[&FIRE].container.len(), 4);
}

#[test]
fn a_piece_the_grill_no_longer_cooks_pops_out_raw() {
    let mut w = survival();
    put_block(&mut w, FIRE, "strata:campfire");
    saved_with_more_places(&mut w, 4, &["strata:stick", "strata:apple"]);
    wait(&mut w, 1);
    assert_eq!(lying(&w, "strata:stick"), 1);
    let on_fire = &w.game.block_entities[&FIRE].container;
    assert_eq!(on_fire.count(item(&w, "strata:apple")), 1);
    assert_eq!(on_fire.count(item(&w, "strata:stick")), 0);
}
