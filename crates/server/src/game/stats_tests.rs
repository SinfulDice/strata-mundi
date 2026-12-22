#![allow(clippy::unwrap_used)]

use super::combat_tests::{dummy, strike};
use super::storage_tests::{put, survival};
use super::tests::{block, mine, wait};
use super::vitals_tests::{id, walk};
use super::*;
use strata_core::content::Face;
use strata_core::physics::MoveInput;
use strata_core::raycast::RayHit;
use strata_core::survival::engine;

fn stat(w: &super::tests::World, name: &'static str) -> u64 {
    w.game.statistics().get(&engine(name))
}

#[test]
fn time_distance_and_jumps_are_counted() {
    let mut w = survival();
    let forward = MoveInput {
        wish: [0.0, 1.0],
        ..MoveInput::default()
    };
    walk(&mut w, forward, 20);
    assert_eq!(stat(&w, "play_time"), 20);
    assert!(stat(&w, "walked") > 100, "{}", stat(&w, "walked"));
    let hop = MoveInput {
        jump: true,
        ..MoveInput::default()
    };
    walk(&mut w, hop, 1);
    wait(&mut w, 15);
    assert_eq!(stat(&w, "jumps"), 1);
}

#[test]
fn blocks_mined_and_placed_count_by_block() {
    let mut w = survival();
    put(&mut w, 0, "strata:diamond_pickaxe", 1);
    mine(&mut w, BlockPos::new(8, 63, 6));
    let stone = id("strata:stone");
    assert_eq!(w.game.statistics().get_for(&engine("mined"), &stone), 1);
    put(&mut w, 0, "strata:cobblestone", 4);
    let cobble = block(&w.content, "strata:cobblestone");
    w.game.place_block(
        &mut w.loader,
        RayHit::middle(BlockPos::new(8, 63, 5), Face::Up),
        cobble,
    );
    let placed = w
        .game
        .statistics()
        .get_for(&engine("placed"), &id("strata:cobblestone"));
    assert_eq!(placed, 1);
}

#[test]
fn blows_damage_and_deaths_are_counted() {
    let mut w = survival();
    put(&mut w, 0, "strata:diamond_sword", 1);
    let target = dummy(&mut w);
    let blow = strike(&mut w, target).unwrap();
    assert_eq!(stat(&w, "blows"), 1);
    assert_eq!(
        stat(&w, "damage_dealt"),
        (blow.amount * 10.0).round() as u64
    );
    w.game.hurt(w.game.player, &engine("fall"), 4.0);
    assert_eq!(stat(&w, "damage_taken"), 40);
    w.game.hurt(w.game.player, &engine("void"), 1000.0);
    w.game.tick(&mut w.loader);
    assert_eq!(stat(&w, "deaths"), 1);
}

#[test]
fn the_dead_only_count_time() {
    let mut w = survival();
    w.game.hurt(w.game.player, &engine("fall"), 1000.0);
    w.game.tick(&mut w.loader);
    let fallen = stat(&w, "fallen");
    w.game.ecs.bodies.get_mut(w.game.player).unwrap().position.y = 80.0;
    wait(&mut w, 30);
    assert_eq!(stat(&w, "fallen"), fallen);
    assert_eq!(stat(&w, "play_time"), 31);
}
