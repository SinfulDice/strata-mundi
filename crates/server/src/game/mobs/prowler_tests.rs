//! The cave prowler of the pack: blind, it goes where the noise was made.

use crate::ecs::Entity;
use crate::game::mind_tests::minded;
use crate::game::mob_tests::{body, fill, spawn, state};
use crate::game::tests::{World, wait};
use crate::game::vitals_tests::{health, place_body, set_health, walk};
use crate::game::*;
use strata_core::inventory::ItemStack;
use strata_core::physics::MoveInput;

const DEN: [f64; 3] = [8.5, 64.0, 18.5];

/// The player at `x`, a prowler ten blocks away that has not heard them.
fn cave() -> (World, Entity) {
    let mut w = minded([8.5, 64.0, 8.5]);
    w.game.daylight = 0.0;
    let prowler = spawn(&mut w, "strata:cave_prowler", DEN);
    (w, prowler)
}

fn away(w: &World, prowler: Entity) -> f64 {
    let feet = body(w, w.game.player).position;
    feet.distance(body(w, prowler).position)
}

/// Walks to and fro for `ticks`; how near it came, and what it cost.
fn pace(w: &mut World, prowler: Entity, sneaks: bool, ticks: u32) -> (f64, f32) {
    set_health(w, 20.0);
    let mut nearest = f64::MAX;
    for turn in 0..ticks / 10 {
        let input = MoveInput {
            wish: [0.0, if turn % 2 == 0 { 1.0 } else { -1.0 }],
            sneak: sneaks,
            ..MoveInput::default()
        };
        walk(w, input, 10);
        nearest = nearest.min(away(w, prowler));
    }
    (nearest, 20.0 - health(w))
}

#[test]
fn it_finds_who_walks_and_not_who_crouches_or_stands_still() {
    let (mut w, prowler) = cave();
    let (nearest, lost) = pace(&mut w, prowler, false, 200);
    assert!(nearest < 2.0 && lost >= 5.0, "{nearest} {lost}");

    for sneaks in [true, false] {
        let (mut w, prowler) = cave();
        // It does not come by chance.
        fill(&mut w, [0, 64, 14], [16, 66, 14], "strata:oak_fence");
        fill(&mut w, [8, 64, 14], [8, 66, 14], "strata:air");
        let lost = match sneaks {
            true => pace(&mut w, prowler, true, 300).1,
            false => {
                wait(&mut w, 300);
                20.0 - health(&w)
            }
        };
        assert_eq!(lost, 0.0, "sneaks: {sneaks}");
        assert!(state(&w, prowler).age > 200);
        let known = &w.game.ecs.thoughts.get(prowler).unwrap().known;
        assert!(known.is_empty(), "it knows of nobody: {known:?}");
    }
}

#[test]
fn even_in_full_light_it_sees_nobody() {
    let (mut w, prowler) = cave();
    w.game.daylight = 1.0;
    place_body(&mut w, DVec3::new(8.5, 64.0, 14.5));
    wait(&mut w, 20);
    assert!(w.game.ecs.thoughts.get(prowler).unwrap().known.is_empty());
}

#[test]
fn a_thing_thrown_draws_it_away_from_the_player() {
    let (mut w, prowler) = cave();
    // On its way to where it heard them.
    walk(
        &mut w,
        MoveInput {
            wish: [0.0, 1.0],
            ..MoveInput::default()
        },
        6,
    );
    wait(&mut w, 15);
    let coming = away(&w, prowler);
    assert!(coming < 9.5, "{coming}");
    let coal = w
        .content
        .items
        .key(&"strata:coal".parse().unwrap())
        .unwrap();
    let stack = ItemStack::new(coal, 1, &w.game.rules);
    // To the east, crouched since.
    w.game.set_look([1.57, 0.4]);
    w.game.throw_all([stack]);
    let mut told = Vec::new();
    for _ in 0..60 {
        wait(&mut w, 1);
        told.extend(w.game.take_messages());
    }
    let feet = body(&w, w.game.player).position;
    let lure = w.game.ecs.drops.iter().next().unwrap().1.body.position;
    assert!(lure.x - feet.x > 2.0, "{lure} from {feet}");
    let hunter = body(&w, prowler).position;
    assert!(hunter.distance(lure) < 2.5, "{hunter} at {lure}");
    assert_eq!(health(&w), 20.0);
    let heard = strata_protocol::EntityAction::Hear;
    let hears = |message: &&ServerMessage| matches!(message, ServerMessage::EntityActed { action, .. } if *action == heard);
    assert!(told.iter().any(|message| hears(&message)), "and it shows");
}

fn signs(w: &mut World, ticks: u32) -> usize {
    let heard = strata_protocol::EntityAction::Hear;
    let mut count = 0;
    for _ in 0..ticks {
        wait(w, 1);
        count += (w.game.take_messages().iter())
            .filter(|message| {
                matches!(message, ServerMessage::EntityActed { action, .. } if *action == heard)
            })
            .count();
    }
    count
}

#[test]
fn it_shows_each_noise_once_even_when_it_starts_over() {
    let (mut w, prowler) = cave();
    let (player, at) = (w.game.player, DVec3::new(8.5, 64.0, 14.5));
    w.game.make_noise(strata_core::mind::Noise::Run, at, player);
    assert_eq!(signs(&mut w, 20), 1);
    // Something else for a moment, then back to what it remembers.
    w.game.ecs.thoughts.get_mut(prowler).unwrap().moves = None;
    assert_eq!(signs(&mut w, 40), 0, "nothing new");
    let elsewhere = DVec3::new(1.5, 64.0, 2.5);
    (w.game).make_noise(strata_core::mind::Noise::Run, elsewhere, player);
    assert_eq!(signs(&mut w, 20), 1);
}

#[test]
fn things_back_from_a_save_make_no_noise() {
    let (mut w, prowler) = cave();
    let coal = w.content.items.key(&"strata:coal".parse().unwrap());
    let stack = ItemStack::new(coal.unwrap(), 1, &w.game.rules);
    let body = strata_core::physics::ItemBody::at(DVec3::new(8.5, 64.0, 12.5), DVec3::ZERO);
    w.game.restore_drops(vec![(stack, body, 40, true)]);
    wait(&mut w, 40);
    assert!(w.game.ecs.thoughts.get(prowler).unwrap().known.is_empty());
}
