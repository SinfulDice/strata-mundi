#![allow(clippy::unwrap_used)]

use super::storage_tests::{item, survival};
use super::tests::{World, block, mine, wait};
use super::vitals_tests::give_hand;
use super::*;
use strata_core::content::Face;

/// A shaft at x = 10, z = 8, open from y = 50 to the surface (stone floor at 49), beside
/// the player standing at (8.5, 64, 8.5).
const WALL: BlockPos = BlockPos::new(9, 63, 8);
const TOP: BlockPos = BlockPos::new(10, 63, 8);
const BOTTOM: i32 = 50;

fn ravine() -> World {
    let mut w = survival();
    for y in BOTTOM..64 {
        assert!(w.loader.set_block(BlockPos::new(10, y, 8), BlockId::AIR));
    }
    w
}

fn ropes_at(w: &World) -> usize {
    let rope = block(&w.content, "strata:rope");
    (0..64)
        .filter(|&y| w.loader.block(BlockPos::new(10, y, 8)) == Some(rope))
        .count()
}

/// Ropes in the inventory and on the ground.
fn ropes_owned(w: &World) -> u32 {
    let rope = item(w, "strata:rope");
    let inventory = w.game.inventory();
    let held: u32 = (inventory.slots.slots.iter().flatten())
        .filter(|stack| stack.item == rope)
        .map(|stack| u32::from(stack.count))
        .sum();
    let ground: u32 = (w.game.ecs.drops.iter())
        .filter(|(_, drop)| drop.stack.item == rope)
        .map(|(_, drop)| u32::from(drop.stack.count))
        .sum();
    held + ground
}

fn unroll(w: &mut World, count: u16) {
    give_hand(w, "strata:rope", count);
    let rope = block(&w.content, "strata:rope");
    let changes = w.game.place_block(&mut w.loader, WALL, Face::East, rope);
    assert!(!changes.is_empty(), "the rope is tied to the wall");
}

#[test]
fn a_rope_unrolls_to_the_ground_and_keeps_the_rest() {
    let mut w = ravine();
    unroll(&mut w, 20);
    assert_eq!(ropes_at(&w), 14, "from y = 63 down to the floor");
    assert_eq!(ropes_owned(&w), 6);
}

#[test]
fn a_short_stack_unrolls_only_its_length() {
    let mut w = ravine();
    unroll(&mut w, 5);
    assert_eq!(ropes_at(&w), 5);
    assert!(w.game.inventory().selected_stack().is_none());
}

#[test]
fn clicking_a_rope_with_rope_lengthens_it_from_its_bottom() {
    let mut w = ravine();
    unroll(&mut w, 4);
    give_hand(&mut w, "strata:rope", 3);
    wait(&mut w, 2);
    let rope = block(&w.content, "strata:rope");
    let changes = w.game.place_block(&mut w.loader, TOP, Face::Up, rope);
    assert!(!changes.is_empty());
    assert_eq!(ropes_at(&w), 7);
}

#[test]
fn breaking_the_top_rolls_the_rope_back_up_without_duplicating_it() {
    let mut w = ravine();
    unroll(&mut w, 20);
    wait(&mut w, 2);
    mine(&mut w, TOP);
    assert_eq!(ropes_at(&w), 0, "every length below goes too");
    wait(&mut w, 40);
    assert_eq!(ropes_owned(&w), 20, "every rope back, none more");
}

#[test]
fn breaking_a_middle_length_keeps_what_is_above() {
    let mut w = ravine();
    unroll(&mut w, 10);
    wait(&mut w, 2);
    let body = w.game.ecs.bodies.get_mut(w.game.player).unwrap();
    body.position = DVec3::new(10.5, 59.0, 8.5);
    mine(&mut w, BlockPos::new(10, 58, 8));
    assert_eq!(ropes_at(&w), 5, "63 to 59 stay");
    wait(&mut w, 40);
    assert_eq!(ropes_owned(&w), 5);
}

#[test]
fn a_rope_needs_a_wall_or_something_above() {
    let mut w = survival();
    for (x, y, z) in
        (8..11).flat_map(|x| (61..64).flat_map(move |y| (7..10).map(move |z| (x, y, z))))
    {
        assert!(w.loader.set_block(BlockPos::new(x, y, z), BlockId::AIR));
    }
    let body = w.game.ecs.bodies.get_mut(w.game.player).unwrap();
    body.position = DVec3::new(6.5, 64.0, 8.5);
    give_hand(&mut w, "strata:rope", 4);
    let rope = block(&w.content, "strata:rope");
    let floor = BlockPos::new(9, 60, 8);
    let changes = w.game.place_block(&mut w.loader, floor, Face::Up, rope);
    assert!(changes.is_empty(), "nothing to hang from on bare ground");
}

fn ladders_at(w: &World, x: i32, z: i32) -> usize {
    let ladder = block(&w.content, "strata:folding_ladder");
    (0..80)
        .filter(|&y| w.loader.block(BlockPos::new(x, y, z)) == Some(ladder))
        .count()
}

fn ladders_owned(w: &World) -> u32 {
    let ladder = item(w, "strata:folding_ladder");
    let inventory = w.game.inventory();
    let held: u32 = (inventory.slots.slots.iter().flatten())
        .filter(|stack| stack.item == ladder)
        .map(|stack| u32::from(stack.count))
        .sum();
    let ground: u32 = (w.game.ecs.drops.iter())
        .filter(|(_, drop)| drop.stack.item == ladder)
        .map(|(_, drop)| u32::from(drop.stack.count))
        .sum();
    held + ground
}

#[test]
fn a_folding_ladder_unfolds_four_high_from_one_item_and_folds_back_whole() {
    let mut w = survival();
    give_hand(&mut w, "strata:folding_ladder", 2);
    let ladder = block(&w.content, "strata:folding_ladder");
    let ground = BlockPos::new(10, 63, 8);
    assert!(!(w.game.place_block(&mut w.loader, ground, Face::Up, ladder)).is_empty());
    assert_eq!(ladders_at(&w, 10, 8), 4);
    assert_eq!(ladders_owned(&w), 1);
    wait(&mut w, 2);
    mine(&mut w, BlockPos::new(10, 64, 8));
    assert_eq!(ladders_at(&w, 10, 8), 0, "the whole ladder folds");
    wait(&mut w, 40);
    assert_eq!(ladders_owned(&w), 2, "one item back, none more");
}

#[test]
fn a_folding_ladder_stops_under_a_ceiling_and_never_joins_another() {
    let mut w = survival();
    assert!(
        w.loader
            .set_block(BlockPos::new(10, 66, 8), block(&w.content, "strata:stone"))
    );
    give_hand(&mut w, "strata:folding_ladder", 2);
    let ladder = block(&w.content, "strata:folding_ladder");
    let ground = BlockPos::new(10, 63, 8);
    assert!(!(w.game.place_block(&mut w.loader, ground, Face::Up, ladder)).is_empty());
    assert_eq!(ladders_at(&w, 10, 8), 2, "64 and 65, under the stone");
    wait(&mut w, 2);
    let beside = BlockPos::new(10, 65, 8);
    let on_top = w.game.place_block(&mut w.loader, beside, Face::Up, ladder);
    assert!(on_top.is_empty(), "the ladder is no block to lean on");
}
