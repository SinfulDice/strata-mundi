//! Where one gets up from a chair: never far away, over a hole or behind a wall.

use super::seat_tests::{feet, is_seated, seated};
use super::tests::{World, block, wait, world};
use super::*;

/// The chair of `seated`, and where the player sat down from.
const CHAIR: BlockPos = BlockPos { x: 10, y: 64, z: 8 };
const FROM: DVec3 = DVec3::new(8.5, 64.0, 8.5);

fn put(w: &mut World, x: i32, y: i32, z: i32, name: &str) {
    let block = match name {
        "" => BlockId::AIR,
        name => block(&w.content, name),
    };
    (w.game).set_block(
        &mut w.loader,
        BlockPos::new(x, y, z),
        block,
        &mut Vec::new(),
    );
}

fn sit_on(w: &mut World, x: i32, y: i32, z: i32) {
    put(w, x, y, z, "strata:oak_chair");
    wait(w, 3);
    let pos = BlockPos::new(x, y, z);
    w.game.use_block(&mut w.loader, pos, [8; 3]);
    let seat = (w.game.ecs.controls.get(w.game.player)).and_then(|c| c.seat);
    assert_eq!(seat.map(|seat| seat.chair), Some(pos));
}

fn stand(w: &mut World) -> DVec3 {
    w.game.ask_to_stand();
    wait(w, 1);
    assert!(!is_seated(w));
    feet(w)
}

fn near(a: DVec3, b: DVec3, reach: f64) -> bool {
    a.distance(b) < reach
}

#[test]
fn from_chair_to_chair_one_gets_up_near_the_last() {
    let mut w = seated();
    sit_on(&mut w, 14, 64, 8);
    sit_on(&mut w, 14, 64, 13);
    let saved = w.game.saved_body().unwrap().position;
    let up = stand(&mut w);
    assert!(near(up, DVec3::new(14.5, 64.0, 13.5), 1.6), "{up}");
    assert_eq!(saved, up, "a save keeps the same place");
}

#[test]
fn a_chair_close_by_still_gives_the_first_place_back() {
    let mut w = seated();
    sit_on(&mut w, 11, 64, 10);
    assert!(near(stand(&mut w), FROM, 0.01));
}

#[test]
fn no_wall_is_crossed_by_changing_chairs() {
    let mut w = seated();
    for (y, z) in (64..68).flat_map(|y| (0..16).map(move |z| (y, z))) {
        put(&mut w, 12, y, z, "strata:stone");
    }
    // Reached all the same (a dishonest client): one stays on that side.
    sit_on(&mut w, 13, 64, 8);
    assert!(stand(&mut w).x > 13.0);
}

#[test]
fn a_place_that_is_gone_is_not_gone_back_to() {
    for hole in [true, false] {
        let mut w = seated();
        for (x, z) in (7..=9).flat_map(|x| (7..=9).map(move |z| (x, z))) {
            match hole {
                true => (60..64).for_each(|y| put(&mut w, x, y, z, "")),
                false => put(&mut w, x, 64, z, "strata:stone"),
            }
        }
        wait(&mut w, 1);
        let saved = w.game.saved_body().unwrap().position;
        let up = stand(&mut w);
        assert_eq!(saved, up);
        assert!(near(up, DVec3::new(10.5, 64.0, 8.5), 1.8), "{up}");
        assert!(up.distance(FROM) > 1.0 && up.y >= 64.0, "{up}");
    }
}

#[test]
fn sitting_does_not_break_a_fall() {
    let mut w = seated();
    stand(&mut w);
    w.game.set_mode(GameMode::Survival);
    let player = w.game.player;
    let life = |w: &World| w.game.ecs.healths.get(player).unwrap().current;
    let full = life(&w);
    let body = w.game.ecs.bodies.get_mut(player).unwrap();
    body.position = DVec3::new(9.5, 76.0, 8.5);
    body.on_ground = false;
    while feet(&w).y > 67.0 {
        wait(&mut w, 1);
    }
    w.game.use_block(&mut w.loader, CHAIR, [8; 3]);
    assert!(is_seated(&w));
    wait(&mut w, 1);
    assert!(life(&w) < full, "a fall of twelve blocks");
}

#[test]
fn who_sits_touches_nothing_under_the_floor() {
    let mut w = seated();
    w.game.set_mode(GameMode::Survival);
    put(&mut w, 10, 63, 8, "strata:lava");
    let life = |w: &World| w.game.ecs.healths.get(w.game.player).unwrap().current;
    let full = life(&w);
    wait(&mut w, 60);
    assert!(is_seated(&w));
    assert_eq!(life(&w), full, "burnt through the floor");
}

#[test]
fn a_chair_under_a_block_is_refused_with_a_word() {
    let mut w = world();
    put(&mut w, 10, 64, 8, "strata:oak_chair");
    put(&mut w, 10, 65, 8, "strata:stone");
    wait(&mut w, 3);
    let place = feet(&w);
    w.game.use_block(&mut w.loader, CHAIR, [8; 3]);
    assert!(!is_seated(&w));
    assert_eq!(feet(&w), place);
    let told = w.game.take_messages().into_iter().any(
        |message| matches!(message, ServerMessage::Notice(notice) if notice.key == "chair-no-room"),
    );
    assert!(told);
}

#[test]
fn sitting_never_raises_the_eyes() {
    let mut w = seated();
    wait(&mut w, 2);
    let eyes = w.game.player_body().unwrap().eyes().y;
    let standing = 64.0 + strata_core::physics::EYE_HEIGHT;
    assert!((eyes - standing).abs() < 1e-6, "{eyes}");
}
