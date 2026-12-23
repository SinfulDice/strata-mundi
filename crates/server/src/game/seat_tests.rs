//! Chairs: sitting holds the body still; standing up gives it back whole.

use super::family_tests::lay;
use super::tests::{World, wait, world};
use super::*;
use strata_core::content::Face;
use strata_core::physics::MoveInput;
use strata_core::raycast::RayHit;

const GROUND: BlockPos = BlockPos { x: 10, y: 63, z: 8 };
const CHAIR: BlockPos = BlockPos { x: 10, y: 64, z: 8 };

pub(super) fn seated() -> World {
    let mut w = world();
    lay(&mut w, RayHit::middle(GROUND, Face::Up), "strata:oak_chair");
    wait(&mut w, 3);
    w.game.use_block(&mut w.loader, CHAIR, [8; 3]);
    assert!(is_seated(&w));
    w
}

pub(super) fn is_seated(w: &World) -> bool {
    w.game
        .ecs
        .controls
        .get(w.game.player)
        .unwrap()
        .seat
        .is_some()
}

fn input(w: &mut World, sequence: u32, input: MoveInput) {
    w.game.queue_input(sequence, input);
    wait(w, 1);
}

pub(super) fn feet(w: &World) -> DVec3 {
    w.game.player_body().unwrap().position
}

#[test]
fn walking_keeps_seated_jumping_and_sneaking_get_up() {
    let walk = MoveInput {
        wish: [0.0, 1.0],
        ..MoveInput::default()
    };
    let jump = MoveInput {
        jump: true,
        ..MoveInput::default()
    };
    let sneak = MoveInput {
        sneak: true,
        ..MoveInput::default()
    };
    for up in [jump, sneak] {
        let mut w = seated();
        let place = feet(&w);
        input(&mut w, 1, walk);
        wait(&mut w, 30);
        assert_eq!(feet(&w), place);
        assert_eq!(w.game.last_sequence(), 1);
        input(&mut w, 2, up);
        assert!(!is_seated(&w));
        assert!((feet(&w) - DVec3::new(8.5, 64.0, 8.5)).length() < 0.3);
        assert!(
            w.game
                .take_messages()
                .contains(&ServerMessage::Seated(None))
        );
    }
}

#[test]
fn a_broken_chair_or_a_blow_gets_the_player_up() {
    let mut w = seated();
    (w.game).set_block(&mut w.loader, CHAIR, BlockId::AIR, &mut Vec::new());
    wait(&mut w, 1);
    assert!(!is_seated(&w));

    let mut w = seated();
    w.game.set_mode(GameMode::Survival);
    let harm = "strata:fall".parse().unwrap();
    assert!(w.game.hurt(w.game.player, &harm, 1.0) > 0.0);
    wait(&mut w, 1);
    assert!(!is_seated(&w));
}

#[test]
fn a_save_keeps_the_player_standing() {
    let w = seated();
    let saved = w.game.saved_body().unwrap();
    assert!((saved.position - DVec3::new(8.5, 64.0, 8.5)).length() < 0.01);
}

#[test]
fn walled_in_one_gets_up_on_the_seat() {
    let mut w = seated();
    let stone = super::tests::block(&w.content, "strata:stone");
    for (x, z) in (7..14).flat_map(|x| (5..12).map(move |z| (x, z))) {
        for y in [64, 65].into_iter().filter(|_| (x, z) != (10, 8)) {
            let there = BlockPos::new(x, y, z);
            (w.game).set_block(&mut w.loader, there, stone, &mut Vec::new());
        }
    }
    w.game.ask_to_stand();
    wait(&mut w, 1);
    assert!((feet(&w).x - 10.5).abs() < 1e-6 && feet(&w).y > 64.5);
}

#[test]
fn teleporting_and_spectating_leave_the_chair() {
    let mut w = seated();
    assert!(w.game.teleport([3.5, 90.0, 3.5]));
    assert!(!is_seated(&w));
    assert_eq!(feet(&w).x, 3.5);
    let mut w = seated();
    w.game.set_mode(GameMode::Spectator);
    assert!(!is_seated(&w));
}
