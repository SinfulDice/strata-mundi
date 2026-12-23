#![allow(clippy::unwrap_used)]

use super::storage_tests::{item, put, survival};
use super::tests::{World, block, wait};
use super::vitals_tests::id;
use super::*;
use strata_core::content::Face;
use strata_core::raycast::RayHit;

/// Two blocks north of the player standing at (8.5, 64, 8.5).
const SPOT: BlockPos = BlockPos::new(8, 64, 6);

fn camp(name: &str) -> World {
    let mut w = survival();
    put(&mut w, 0, name, 1);
    let spot = block(&w.content, name);
    let changes = (w.game).place_block(
        &mut w.loader,
        RayHit::middle(BlockPos::new(8, 63, 6), Face::Up),
        spot,
    );
    assert!(!changes.is_empty());
    wait(&mut w, 2);
    w.game.take_messages();
    w.game.set_spawn(DVec3::new(2.5, 64.0, 2.5));
    w
}

fn sleeping(w: &World) -> bool {
    (w.game.ecs.controls.get(w.game.player))
        .unwrap()
        .sleeping
        .is_some()
}

fn sleep_the_night(w: &mut World) -> bool {
    w.game.set_daylight(0.0);
    w.game.use_block(&mut w.loader, SPOT, [8; 3]);
    assert!(sleeping(w));
    wait(w, 100);
    w.game.take_morning()
}

#[test]
fn a_tent_skips_the_night_without_moving_the_respawn_point() {
    let mut w = camp("strata:tent");
    assert!(sleep_the_night(&mut w));
    assert!(!sleeping(&w));
    assert_eq!(w.game.bed(), None, "no respawn point set");
    let tent = block(&w.content, "strata:tent");
    let placed = w.loader.block(SPOT).unwrap();
    assert_eq!(
        w.game.rules.block_item(placed),
        w.game.rules.block_item(tent)
    );
}

#[test]
fn a_sleeping_bag_skips_the_night_and_rolls_itself_up() {
    let mut w = camp("strata:sleeping_bag");
    assert!(w.game.inventory().selected_stack().is_none());
    assert!(sleep_the_night(&mut w));
    assert_eq!(w.game.bed(), None, "no respawn point set");
    assert_eq!(w.loader.block(SPOT), Some(BlockId::AIR));
    let bag = item(&w, "strata:sleeping_bag");
    let owned = (w.game.inventory().slots.slots.iter().flatten())
        .filter(|stack| stack.item == bag)
        .count();
    assert_eq!(owned, 1);
}

#[test]
fn a_tent_keeps_a_bed_already_set() {
    let mut w = camp("strata:tent");
    w.game
        .set_bed(Some((id("strata:terra"), BlockPos::new(1, 64, 1))));
    let before = w.game.respawn_bed();
    assert!(sleep_the_night(&mut w));
    assert_eq!(w.game.respawn_bed(), before);
}

#[test]
fn a_tent_is_slept_in_only_at_night() {
    let mut w = camp("strata:tent");
    w.game.set_daylight(1.0);
    w.game.use_block(&mut w.loader, SPOT, [8; 3]);
    assert!(!sleeping(&w));
}
