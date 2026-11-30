#![allow(clippy::unwrap_used)]

use super::anvil_tests::{click, item, stack};
use super::tests::{World, block, wait, world};
use super::*;
use strata_core::cooking::{FURNACE_OUTPUT, FurnaceState};
use strata_core::inventory::{Click, ItemStack, SlotRef};

const SPOT: BlockPos = BlockPos::new(10, 64, 10);
const OUTPUT: SlotRef = SlotRef::open(FURNACE_OUTPUT);

/// A survival world with a furnace of `name` opened at `SPOT`, holding `results` in its
/// output and `experience` stored.
fn furnace_with(name: &str, results: u16, experience: f32) -> World {
    let mut w = world();
    w.game.set_mode(GameMode::Survival);
    assert!(w.loader.set_block(SPOT, block(&w.content, name)));
    assert!(w.game.open_block(&w.loader, SPOT));
    let ingots = (results > 0).then(|| stack(&w, "strata:iron_ingot", results));
    let entity = w.game.block_entities.get_mut(&SPOT).unwrap();
    entity.container.slots[FURNACE_OUTPUT] = ingots;
    entity.furnace = Some(FurnaceState {
        experience,
        ..FurnaceState::default()
    });
    w
}

fn points(w: &World) -> u32 {
    w.game.experience(w.game.player).points
}

fn stored(w: &World) -> f32 {
    w.game.block_entities[&SPOT]
        .furnace
        .as_ref()
        .unwrap()
        .experience
}

#[test]
fn a_share_is_given_and_its_fraction_stays_in_the_furnace() {
    let mut w = furnace_with("strata:furnace", 3, 2.1);
    click(&mut w, OUTPUT, Click::Secondary);
    assert_eq!(points(&w), 1, "two thirds of 2.1, whole points only");
    assert!((stored(&w) - 1.1).abs() < 1e-4, "the rest waits");
    click(&mut w, SlotRef::player(20), Click::Primary);
    click(&mut w, OUTPUT, Click::Primary);
    assert_eq!(points(&w), 2, "2.1 in all, rounded once emptied");
    assert_eq!(stored(&w), 0.0);
}

#[test]
fn taking_results_one_by_one_creates_no_experience() {
    let mut w = furnace_with("strata:furnace", 64, 44.8);
    for left in (0..64u16).rev() {
        let entity = w.game.block_entities.get_mut(&SPOT).unwrap();
        let output = &mut entity.container.slots[FURNACE_OUTPUT];
        *output = output.take().filter(|_| left > 0).map(|mut s| {
            s.count = left;
            s
        });
        w.game.furnace_output_taken(SPOT, left + 1, left);
    }
    assert_eq!(points(&w), 45, "44.8 rounded, not one point more");
    assert_eq!(stored(&w), 0.0);
}

#[test]
fn a_shift_click_on_the_output_gives_everything() {
    let mut w = furnace_with("strata:furnace", 3, 2.1);
    click(&mut w, OUTPUT, Click::Transfer);
    let ingots = w
        .game
        .inventory()
        .slots
        .count(item(&w, "strata:iron_ingot"));
    assert_eq!(ingots, 3);
    assert_eq!(points(&w), 2);
}

#[test]
fn a_double_output_gives_the_experience_of_each_cooking_once() {
    let mut w = furnace_with("strata:iron_furnace", 0, 0.0);
    let give = |w: &mut World, slot: usize, name: &str, count: u16| {
        let stack = ItemStack::new(item(w, name), count, &w.game.rules);
        w.game
            .with_inventory(|inventory, _| inventory.slots.slots[slot] = Some(stack));
        click(w, SlotRef::player(slot), Click::Transfer);
    };
    give(&mut w, 9, "strata:output_module", 1);
    give(&mut w, 10, "strata:iron_ore", 3);
    give(&mut w, 11, "strata:coal", 2);
    wait(&mut w, 800);
    let output = w.game.block_entities[&SPOT].container.get(FURNACE_OUTPUT);
    assert_eq!(output.map(|s| s.count), Some(6), "two ingots per cooking");
    assert!(
        (stored(&w) - 2.1).abs() < 1e-4,
        "0.7 per cooking, not per ingot"
    );
    click(&mut w, OUTPUT, Click::Transfer);
    assert_eq!(points(&w), 2);
}
