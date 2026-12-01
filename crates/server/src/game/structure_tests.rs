use super::tests::{block, wait, world};
use super::*;
use strata_core::content::Face;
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
