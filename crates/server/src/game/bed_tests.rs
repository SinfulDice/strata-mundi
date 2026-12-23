#![allow(clippy::unwrap_used)]

use super::storage_tests::{item, put, survival};
use super::tests::{World, block, mine, wait};
use super::vitals_tests::{id, put_block, set_health};
use super::*;
use strata_core::content::Face;
use strata_core::raycast::RayHit;
use strata_core::survival::engine;
use strata_protocol::ServerMessage;
use strata_protocol::commands::Feedback;

/// The player at (8.5, 64, 8.5) looks north: the foot goes 2 blocks north, its head
/// behind it.
const FOOT: BlockPos = BlockPos::new(8, 64, 6);
const HEAD: BlockPos = BlockPos::new(8, 64, 5);

fn bedroom() -> World {
    let mut w = survival();
    put(&mut w, 0, "strata:red_bed", 1);
    let bed = block(&w.content, "strata:red_bed");
    w.game.place_block(
        &mut w.loader,
        RayHit::middle(BlockPos::new(8, 63, 6), Face::Up),
        bed,
    );
    wait(&mut w, 2);
    w.game.take_messages();
    w
}

fn notices(w: &mut World) -> Vec<String> {
    w.game
        .take_messages()
        .into_iter()
        .filter_map(|message| match message {
            ServerMessage::Notice(Feedback { key, .. }) => Some(key),
            _ => None,
        })
        .collect()
}

fn sleeping(w: &World) -> bool {
    w.game
        .ecs
        .controls
        .get(w.game.player)
        .unwrap()
        .sleeping
        .is_some()
}

fn is_bed(w: &World, pos: BlockPos) -> bool {
    w.game
        .rules
        .beds
        .get(w.loader.block(pos).unwrap())
        .is_some()
}

fn die_and_respawn(w: &mut World) -> DVec3 {
    w.game.hurt(w.game.player, &engine("fall"), 1000.0);
    w.game.tick(&mut w.loader);
    assert!(w.game.is_dead());
    assert!(w.game.respawn(&w.loader));
    w.game.player_body().unwrap().position
}

#[test]
fn a_bed_lies_in_two_halves_away_from_the_player() {
    let w = bedroom();
    assert!(is_bed(&w, FOOT) && is_bed(&w, HEAD));
    let half = w
        .game
        .rules
        .beds
        .get(w.loader.block(FOOT).unwrap())
        .unwrap();
    assert_eq!(half.other_pos(FOOT), HEAD);
    assert!(w.game.inventory().selected_stack().is_none());
}

#[test]
fn a_bed_sets_the_respawn_point_and_the_player_comes_back_beside_it() {
    let mut w = bedroom();
    w.game.set_spawn(DVec3::new(2.5, 64.0, 2.5));
    w.game.set_daylight(1.0);
    w.game.use_block(&mut w.loader, HEAD, [8; 3]);
    assert_eq!(notices(&mut w), ["bed-set", "bed-too-early"]);
    assert_eq!(w.game.bed(), Some(FOOT));
    assert!(!sleeping(&w));
    let back = die_and_respawn(&mut w);
    assert!(back.distance(DVec3::new(8.5, 64.0, 6.5)) <= 1.0, "{back}");
}

#[test]
fn sleeping_through_the_night_brings_the_morning() {
    let mut w = bedroom();
    w.game.set_daylight(0.0);
    w.game.use_block(&mut w.loader, FOOT, [8; 3]);
    assert!(sleeping(&w));
    wait(&mut w, 99);
    assert!(!w.game.take_morning());
    wait(&mut w, 1);
    assert!(w.game.take_morning());
    assert!(!sleeping(&w));
    assert!(
        w.game
            .take_messages()
            .contains(&ServerMessage::Sleeping(false))
    );
}

#[test]
fn a_hit_or_a_step_gets_the_sleeper_up() {
    let mut w = bedroom();
    w.game.set_daylight(0.0);
    w.game.use_block(&mut w.loader, FOOT, [8; 3]);
    w.game.hurt(w.game.player, &engine("attack"), 1.0);
    assert!(!sleeping(&w));
    wait(&mut w, 2);
    w.game.use_block(&mut w.loader, FOOT, [8; 3]);
    let step = strata_core::physics::MoveInput {
        wish: [0.0, 1.0],
        ..Default::default()
    };
    w.game.queue_input(1, step);
    assert!(!sleeping(&w));
    wait(&mut w, 2);
    w.game.use_block(&mut w.loader, FOOT, [8; 3]);
    assert!(sleeping(&w));
    let start = strata_protocol::WorldAction::StartBreak {
        pos: BlockPos::new(9, 63, 9),
        face: Face::Up,
    };
    w.game
        .request_action(&mut w.loader, strata_protocol::ActionId(1), start);
    assert!(!sleeping(&w), "hitting a block gets the sleeper up");
}

#[test]
fn danger_close_by_keeps_the_player_awake() {
    let mut w = bedroom();
    w.game.set_daylight(0.0);
    let creature = w.game.ecs.entities.spawn();
    let at = DVec3::new(10.5, 64.0, 6.5);
    w.game
        .ecs
        .bodies
        .insert(creature, strata_core::physics::Body::at(at));
    w.game
        .ecs
        .healths
        .insert(creature, strata_core::survival::Health::full(20.0));
    w.game.use_block(&mut w.loader, FOOT, [8; 3]);
    assert!(notices(&mut w).contains(&"bed-danger".to_owned()));
    assert!(!sleeping(&w));
    // A training dummy is no danger.
    w.game.ecs.despawn(creature);
    let kind = w
        .content
        .entities
        .key(&"strata:training_dummy".parse().unwrap())
        .unwrap();
    w.game.spawn_dummy(kind, at, 0.0).unwrap();
    wait(&mut w, 2);
    w.game.use_block(&mut w.loader, FOOT, [8; 3]);
    assert!(sleeping(&w));
}

#[test]
fn breaking_a_half_takes_the_bed_and_the_player_comes_back_at_the_spawn() {
    let mut w = bedroom();
    w.game.set_spawn(DVec3::new(2.5, 64.0, 2.5));
    w.game.use_block(&mut w.loader, FOOT, [8; 3]);
    put(&mut w, 0, "strata:diamond_axe", 1);
    assert_eq!(w.game.bed(), Some(FOOT));
    mine(&mut w, HEAD);
    assert_eq!(w.game.bed(), None, "forgotten at once");
    assert_eq!(w.loader.block(FOOT), Some(BlockId::AIR));
    assert_eq!(w.loader.block(HEAD), Some(BlockId::AIR));
    let bed_item = item(&w, "strata:red_bed");
    let dropped: u16 = (w.game.ecs.drops.iter())
        .filter(|(_, d)| d.stack.item == bed_item)
        .map(|(_, d)| d.stack.count)
        .sum();
    assert_eq!(dropped, 1);
    w.game.take_messages();
    let back = die_and_respawn(&mut w);
    assert_eq!(back, DVec3::new(2.5, 64.0, 2.5));
    assert_eq!(w.game.bed(), None);
}

#[test]
fn a_bed_out_of_the_loaded_world_is_checked_once_its_column_arrives() {
    let mut w = bedroom();
    w.game.set_spawn(DVec3::new(2.5, 64.0, 2.5));
    let far = BlockPos::new(40, 70, 8);
    w.game
        .set_world_seed(1, &strata_core::dimension::DimensionId(id("strata:terra")));
    w.game.set_bed(Some((id("strata:terra"), far)));
    let back = die_and_respawn(&mut w);
    assert_eq!(back, DVec3::new(40.5, 71.0, 8.5), "waits on the bed");
    let empty = strata_core::chunk::Column::empty(far.column());
    w.loader.insert(empty);
    w.game.take_messages();
    wait(&mut w, 1);
    assert!(notices(&mut w).contains(&"bed-missing".to_owned()));
    let at = w.game.player_body().unwrap().position;
    assert!((at.x - 2.5).abs() < 0.5 && (at.z - 2.5).abs() < 0.5, "{at}");
    assert_eq!(w.game.bed(), None);
}

#[test]
fn a_bed_of_another_dimension_is_not_where_the_player_comes_back() {
    let mut w = bedroom();
    w.game.set_spawn(DVec3::new(2.5, 64.0, 2.5));
    w.game
        .set_world_seed(1, &strata_core::dimension::DimensionId(id("strata:terra")));
    w.game.set_bed(Some((id("strata:elsewhere"), FOOT)));
    assert_eq!(w.game.bed(), None);
    assert_eq!(die_and_respawn(&mut w), DVec3::new(2.5, 64.0, 2.5));
    assert_eq!(
        w.game.respawn_bed(),
        Some((id("strata:elsewhere"), FOOT)),
        "kept"
    );
}

#[test]
fn an_obstructed_bed_sends_the_player_to_the_spawn() {
    let mut w = bedroom();
    w.game.set_spawn(DVec3::new(2.5, 64.0, 2.5));
    w.game.use_block(&mut w.loader, FOOT, [8; 3]);
    for x in 6..=10 {
        for z in 3..=8 {
            for y in [64, 65, 66] {
                let pos = BlockPos::new(x, y, z);
                if pos != FOOT && pos != HEAD {
                    put_block(&mut w, pos, "strata:stone");
                }
            }
        }
    }
    set_health(&mut w, 20.0);
    let back = die_and_respawn(&mut w);
    assert_eq!(back, DVec3::new(2.5, 64.0, 2.5));
}
