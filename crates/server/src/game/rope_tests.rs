#![allow(clippy::unwrap_used)]

use super::storage_tests::{item, survival};
use super::tests::{World, block, mine, wait};
use super::vitals_tests::{give_hand, put_block};
use super::*;
use strata_core::content::Face;
use strata_core::raycast::RayHit;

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
    let changes = w
        .game
        .place_block(&mut w.loader, RayHit::middle(WALL, Face::East), rope);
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
    let changes = w
        .game
        .place_block(&mut w.loader, RayHit::middle(TOP, Face::Up), rope);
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
    let changes = w
        .game
        .place_block(&mut w.loader, RayHit::middle(floor, Face::Up), rope);
    assert!(changes.is_empty(), "nothing to hang from on bare ground");
}

fn ladders_at(w: &World, x: i32, z: i32) -> usize {
    let lengths = [
        block(&w.content, "strata:folding_ladder"),
        block(&w.content, "strata:folding_ladder_rung"),
    ];
    (0..80)
        .filter(|&y| lengths.contains(&w.loader.block(BlockPos::new(x, y, z)).unwrap()))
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
    assert!(
        !(w.game
            .place_block(&mut w.loader, RayHit::middle(ground, Face::Up), ladder))
        .is_empty()
    );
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
    assert!(
        !(w.game
            .place_block(&mut w.loader, RayHit::middle(ground, Face::Up), ladder))
        .is_empty()
    );
    assert_eq!(ladders_at(&w, 10, 8), 2, "64 and 65, under the stone");
    wait(&mut w, 2);
    let beside = BlockPos::new(10, 65, 8);
    let on_top = w
        .game
        .place_block(&mut w.loader, RayHit::middle(beside, Face::Up), ladder);
    assert!(on_top.is_empty(), "the ladder is no block to lean on");
}

fn put_up_ladder(w: &mut World) {
    give_hand(w, "strata:folding_ladder", 1);
    let ladder = block(&w.content, "strata:folding_ladder");
    let ground = BlockPos::new(10, 63, 8);
    assert!(
        !(w.game
            .place_block(&mut w.loader, RayHit::middle(ground, Face::Up), ladder))
        .is_empty()
    );
    assert_eq!(ladders_at(w, 10, 8), 4);
    wait(w, 2);
}

/// The ladder as items, plus one if its foot still stands.
fn ladder_worth(w: &World) -> u32 {
    let foot = block(&w.content, "strata:folding_ladder");
    let standing = (60..70).any(|y| w.loader.block(BlockPos::new(10, y, 8)) == Some(foot));
    ladders_owned(w) + u32::from(standing)
}

#[test]
fn only_the_foot_of_a_ladder_holds_its_item() {
    let mut w = survival();
    put_up_ladder(&mut w);
    let foot = block(&w.content, "strata:folding_ladder");
    let rung = block(&w.content, "strata:folding_ladder_rung");
    assert_eq!(w.loader.block(BlockPos::new(10, 64, 8)), Some(foot));
    assert_eq!(w.loader.block(BlockPos::new(10, 67, 8)), Some(rung));
    assert_eq!(ladder_worth(&w), 1);
}

#[test]
fn a_hammer_through_a_ladder_gives_one_ladder_back() {
    let mut w = survival();
    put_up_ladder(&mut w);
    give_hand(&mut w, "strata:iron_hammer", 1);
    let tool = w.game.held_tool().unwrap();
    let cells: Vec<BlockPos> = (64..68).rev().map(|y| BlockPos::new(10, y, 8)).collect();
    let (mut heap, mut changes) = (Vec::new(), Vec::new());
    w.game
        .break_area(&mut w.loader, (cells, &tool), &mut heap, &mut changes);
    w.game.spawn_loot(heap, BlockPos::new(10, 64, 8));
    wait(&mut w, 40);
    assert_eq!(ladders_at(&w, 10, 8), 0);
    assert_eq!(ladder_worth(&w), 1);
}

#[test]
fn a_ladder_losing_its_ground_drops_one_ladder() {
    let mut w = survival();
    put_up_ladder(&mut w);
    let mut changes = Vec::new();
    w.game.set_block(
        &mut w.loader,
        BlockPos::new(10, 63, 8),
        BlockId::AIR,
        &mut changes,
    );
    wait(&mut w, 60);
    assert_eq!(ladders_at(&w, 10, 8), 0, "every length falls with its foot");
    assert_eq!(ladder_worth(&w), 1);
}

#[test]
fn a_burning_ladder_never_makes_more_than_one() {
    let mut w = survival();
    put_up_ladder(&mut w);
    put_block(&mut w, BlockPos::new(11, 64, 8), "strata:fire");
    for _ in 0..30 {
        wait(&mut w, 100);
        assert!(ladder_worth(&w) <= 1);
        let rungs = ladders_at(&w, 10, 8);
        assert!(
            rungs == 0 || ladder_worth(&w) == 1,
            "no length without its foot"
        );
    }
}

#[test]
fn a_hammer_through_a_rope_keeps_one_item_per_length() {
    let mut w = ravine();
    unroll(&mut w, 6);
    give_hand(&mut w, "strata:iron_hammer", 1);
    let tool = w.game.held_tool().unwrap();
    let cells = vec![TOP, BlockPos::new(10, 61, 8)];
    let (mut heap, mut changes) = (Vec::new(), Vec::new());
    w.game
        .break_area(&mut w.loader, (cells, &tool), &mut heap, &mut changes);
    w.game.spawn_loot(heap, TOP);
    wait(&mut w, 200);
    let standing = u32::try_from(ropes_at(&w)).unwrap();
    assert_eq!(standing, 4, "the walls hold the rest");
    assert_eq!(ropes_owned(&w) + standing, 6);
}
