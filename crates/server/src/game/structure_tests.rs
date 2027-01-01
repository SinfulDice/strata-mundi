#![allow(clippy::unwrap_used)]

use super::tests::{block, wait, world};
use super::*;
use strata_core::content::Face;
use strata_core::inventory::ItemStack;
use strata_core::structure::StructureSettings;

fn planks(w: &tests::World) -> BlockId {
    block(&w.content, "strata:oak_planks")
}

/// A two-block post at (12, 8) holding a beam reaching three blocks out along -x, over
/// the player's head, written straight into the columns as a generator would.
fn post_and_beam(w: &mut tests::World) {
    let planks = planks(w);
    for y in 64..66 {
        w.loader.set_block(BlockPos::new(12, y, 8), planks);
    }
    for x in 9..13 {
        w.loader.set_block(BlockPos::new(x, 66, 8), planks);
    }
}

#[test]
fn breaking_the_post_brings_the_beam_down() {
    let mut w = world();
    post_and_beam(&mut w);
    wait(&mut w, 5);
    assert_eq!(w.loader.block(BlockPos::new(9, 66, 8)), Some(planks(&w)));
    let mut changes = w.game.break_block(&mut w.loader, BlockPos::new(12, 64, 8));
    changes.extend(w.game.tick(&mut w.loader));
    assert_eq!(w.loader.block(BlockPos::new(9, 66, 8)), Some(BlockId::AIR));
    assert_eq!(w.loader.block(BlockPos::new(9, 64, 8)), Some(planks(&w)));
    assert!(changes.contains(&(BlockPos::new(9, 64, 8), planks(&w))));
}

#[test]
fn without_the_option_the_beam_floats() {
    let mut w = world();
    w.game
        .set_structure_settings(StructureSettings::older_world());
    post_and_beam(&mut w);
    w.game.break_block(&mut w.loader, BlockPos::new(12, 64, 8));
    wait(&mut w, 5);
    assert_eq!(w.loader.block(BlockPos::new(9, 66, 8)), Some(planks(&w)));
}

/// Whether the far end of a beam floating as generated stays up once the other end, ten
/// blocks away, is broken.
fn far_end_stays(radius: u16) -> bool {
    let mut w = world();
    w.game.set_structure_settings(StructureSettings {
        radius,
        ..StructureSettings::default()
    });
    let planks = planks(&w);
    for x in 2..=12 {
        w.loader.set_block(BlockPos::new(x, 66, 8), planks);
    }
    let end = BlockPos::new(12, 66, 8);
    assert!(!w.game.break_block(&mut w.loader, end).is_empty());
    wait(&mut w, 40);
    w.loader.block(BlockPos::new(2, 66, 8)) == Some(planks)
}

#[test]
fn the_radius_says_how_far_a_change_brings_things_down() {
    assert!(!far_end_stays(16), "the whole beam is looked at");
    assert!(far_end_stays(4), "beyond four blocks, counted as held");
}

#[test]
fn a_placed_block_beyond_its_reach_falls() {
    let mut w = world();
    post_and_beam(&mut w);
    let planks = planks(&w);
    tests::place(&mut w, BlockPos::new(9, 66, 8), Face::West, planks);
    wait(&mut w, 1);
    assert_eq!(w.loader.block(BlockPos::new(8, 66, 8)), Some(planks));
    wait(&mut w, 2);
    tests::place(&mut w, BlockPos::new(8, 66, 8), Face::West, planks);
    wait(&mut w, 1);
    assert_eq!(w.loader.block(BlockPos::new(7, 66, 8)), Some(BlockId::AIR));
    assert_eq!(w.loader.block(BlockPos::new(7, 64, 8)), Some(planks));
}

#[test]
fn a_falling_block_lifts_the_player_and_the_items_beneath() {
    let mut w = world();
    let planks = planks(&w);
    w.game.spawn_drop(
        ItemStack::new(w.game.rules.block_item(planks).unwrap(), 1, &w.game.rules),
        DVec3::new(6.5, 64.0, 8.5),
        DVec3::ZERO,
    );
    let mut changes = Vec::new();
    w.game
        .set_block(&mut w.loader, BlockPos::new(8, 67, 8), planks, &mut changes);
    w.game
        .set_block(&mut w.loader, BlockPos::new(6, 66, 8), planks, &mut changes);
    w.game.tick(&mut w.loader);
    assert_eq!(w.loader.block(BlockPos::new(8, 64, 8)), Some(planks));
    assert!(w.game.player_body().unwrap().position.y >= 65.0);
    assert_eq!(w.loader.block(BlockPos::new(6, 64, 8)), Some(planks));
    let lifted = w
        .game
        .ecs
        .drops
        .iter()
        .all(|(_, d)| d.body.position.y >= 65.0);
    assert!(lifted);
}

#[test]
fn a_crushed_flower_leaves_its_item() {
    let mut w = world();
    let poppy = block(&w.content, "strata:poppy");
    w.loader.set_block(BlockPos::new(4, 64, 4), poppy);
    let mut changes = Vec::new();
    let gravel = block(&w.content, "strata:gravel");
    w.game
        .set_block(&mut w.loader, BlockPos::new(4, 68, 4), gravel, &mut changes);
    w.game.tick(&mut w.loader);
    assert_eq!(w.loader.block(BlockPos::new(4, 64, 4)), Some(gravel));
    let item = w.game.rules.block_item(poppy);
    assert!(
        w.game
            .ecs
            .drops
            .iter()
            .any(|(_, d)| Some(d.stack.item) == item)
    );
}

#[test]
fn the_client_is_told_on_arrival_and_on_change() {
    let mut w = world();
    w.game.take_messages();
    w.game.send_structure();
    let told = w.game.take_messages();
    assert!(told.contains(&ServerMessage::StructuralIntegrity(Some(16))));
    w.game
        .set_structure_settings(StructureSettings::older_world());
    w.game
        .set_structure_settings(StructureSettings::older_world());
    let told = w.game.take_messages();
    let count = told
        .iter()
        .filter(|m| **m == ServerMessage::StructuralIntegrity(None))
        .count();
    assert_eq!(count, 1);
}
