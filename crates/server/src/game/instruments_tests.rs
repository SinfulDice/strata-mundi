#![allow(clippy::unwrap_used)]

use super::storage_tests::{put, request, survival};
use super::tests::wait;
use super::vitals_tests::id;
use super::*;
use strata_core::book::compass_target;
use strata_protocol::{InventoryRequest, Landmark};

fn landmarks_told(w: &mut super::tests::World) -> Option<Vec<Landmark>> {
    w.game
        .take_messages()
        .into_iter()
        .rev()
        .find_map(|m| match m {
            ServerMessage::Landmarks(landmarks) => Some(landmarks),
            _ => None,
        })
}

#[test]
fn the_spawn_and_the_bed_are_told_once_and_again_when_the_bed_changes() {
    let mut w = survival();
    w.game.set_spawn(DVec3::new(2.5, 64.0, 2.5));
    wait(&mut w, 1);
    let first = landmarks_told(&mut w).unwrap();
    assert_eq!(first.len(), 1);
    assert_eq!(first[0].kind, id("strata:spawn"));
    assert_eq!(first[0].position, [2.5, 64.0, 2.5]);
    wait(&mut w, 1);
    assert_eq!(landmarks_told(&mut w), None, "nothing new");
    w.game
        .set_world_seed(1, &strata_core::dimension::DimensionId(id("strata:terra")));
    w.game
        .set_bed(Some((id("strata:terra"), BlockPos::new(10, 64, 4))));
    wait(&mut w, 1);
    let bed = landmarks_told(&mut w).unwrap();
    let bed = bed.iter().find(|l| l.kind == id("strata:bed")).unwrap();
    assert_eq!(bed.position, [10.5, 64.5, 4.5]);
}

#[test]
fn the_spawn_is_no_landmark_in_another_dimension() {
    let mut w = survival();
    w.game.set_spawn(DVec3::new(2.5, 64.0, 2.5));
    w.game.set_spawn_dimension(id("strata:terra"));
    let dimension = |name| strata_core::dimension::DimensionId(id(name));
    w.game.set_world_seed(1, &dimension("strata:infernum"));
    wait(&mut w, 1);
    assert_eq!(landmarks_told(&mut w), Some(Vec::new()));
    w.game.set_world_seed(1, &dimension("strata:terra"));
    wait(&mut w, 1);
    assert_eq!(landmarks_told(&mut w).unwrap().len(), 1);
}

#[test]
fn a_compass_in_hand_turns_toward_the_bed_and_nothing_else_does() {
    let mut w = survival();
    put(&mut w, 0, "strata:compass", 1);
    put(&mut w, 1, "strata:clock", 1);
    let turn = |slot, target: &str| InventoryRequest::TurnCompass {
        slot,
        target: id(target),
    };
    w.game.take_messages();
    request(&mut w, turn(0, "strata:bed"));
    let told = w.game.take_messages().into_iter().find_map(|m| match m {
        ServerMessage::Notice(notice) => Some(notice),
        _ => None,
    });
    let told = told.unwrap();
    assert_eq!(told.key, "compass-turned");
    assert_eq!(told.args[0].1, "landmark-strata-bed");
    let target = |w: &super::tests::World, slot: usize| {
        compass_target(&w.game.inventory().slots.slots[slot].as_ref().unwrap().data)
    };
    assert_eq!(target(&w, 0), Some(id("strata:bed")));
    request(&mut w, turn(0, "strata:nowhere"));
    assert_eq!(
        target(&w, 0),
        Some(id("strata:bed")),
        "unknown kind refused"
    );
    request(&mut w, turn(1, "strata:bed"));
    assert_eq!(
        target(&w, 1),
        None,
        "a clock is no compass, and not in hand"
    );
}
