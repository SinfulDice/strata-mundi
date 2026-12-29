//! Leading an animal, tying it, and what becomes of the leash.

use super::raise_tests::{dropped, farm, give, item, ranch, tend};
use crate::ecs::Entity;
use crate::game::mob_tests::{body, fill, spawn, state};
use crate::game::tests::{World, wait};
use crate::game::vitals_tests::place_body;
use crate::game::{GameMode, Tether};
use glam::DVec3;
use strata_core::coords::BlockPos;
use strata_core::inventory::ItemStack;

const POST: BlockPos = BlockPos { x: 8, y: 64, z: 5 };

fn leashes(w: &World) -> u32 {
    let inventory = w.game.inventory();
    let id = item(w, "strata:leash");
    inventory.slots.count(id) + u32::from(dropped(w, "strata:leash"))
}

fn tether(w: &World, mob: Entity) -> Option<Tether> {
    state(w, mob).tether
}

/// A cow on a leash held by the player, one leash left in hand.
fn led(w: &mut World) -> Entity {
    let cow = spawn(w, "strata:cow", [8.5, 64.0, 6.5]);
    give(w, "strata:leash", 2);
    assert!(tend(w, cow));
    assert_eq!((leashes(w), tether(w, cow).unwrap().post), (1, None));
    cow
}

fn empty_hand(w: &mut World) {
    w.game.with_inventory(|inventory, _| {
        inventory.slots.drain();
    });
}

fn away(w: &World, mob: Entity) -> f64 {
    let player = w.game.player_body().unwrap().position;
    player.distance(body(w, mob).position)
}

#[test]
fn a_led_cow_follows_and_a_wild_one_does_not() {
    let mut w = farm();
    let cow = led(&mut w);
    let other = spawn(&mut w, "strata:cow", [7.0, 64.0, 6.5]);
    place_body(&mut w, DVec3::new(8.5, 64.0, 17.5));
    wait(&mut w, 200);
    assert!(away(&w, cow) < 4.0, "{}", away(&w, cow));
    assert!(away(&w, other) > 10.0);
    assert!(state(&w, cow).is_kept());
}

#[test]
fn a_wall_holds_it_and_the_leash_comes_off() {
    let mut w = farm();
    fill(&mut w, [-16, 64, 12], [31, 67, 12], "strata:stone");
    let cow = led(&mut w);
    place_body(&mut w, DVec3::new(8.5, 64.0, 14.5));
    wait(&mut w, 200);
    assert!(body(&w, cow).position.z < 11.6, "through the wall");
    assert!(tether(&w, cow).is_some());
    place_body(&mut w, DVec3::new(8.5, 64.0, 25.5));
    wait(&mut w, 5);
    assert!(tether(&w, cow).is_none());
    assert_eq!((leashes(&w), dropped(&w, "strata:leash")), (2, 1));
}

#[test]
fn it_is_tied_to_a_fence_until_that_goes() {
    let mut w = farm();
    fill(&mut w, [8, 64, 5], [8, 64, 5], "strata:oak_fence");
    let cow = led(&mut w);
    wait(&mut w, 2);
    assert!(w.game.use_post(&w.loader, POST));
    assert_eq!(tether(&w, cow).unwrap().post, Some(POST));
    place_body(&mut w, DVec3::new(8.5, 64.0, 27.5));
    let far = DVec3::new(8.5, 64.0, 14.5);
    w.game.ecs.bodies.get_mut(cow).unwrap().position = far;
    wait(&mut w, 150);
    let post = DVec3::new(8.5, 64.0, 5.5);
    assert!(body(&w, cow).position.distance(post) < 6.1);
    fill(&mut w, [8, 64, 5], [8, 64, 5], "strata:air");
    wait(&mut w, 2);
    assert!(tether(&w, cow).is_none());
    assert_eq!(leashes(&w), 2);
}

#[test]
fn a_tied_one_is_taken_back_in_hand_and_let_go() {
    let mut w = farm();
    fill(&mut w, [8, 64, 5], [8, 64, 5], "strata:oak_fence");
    let cow = led(&mut w);
    empty_hand(&mut w);
    wait(&mut w, 2);
    assert!(w.game.use_post(&w.loader, POST));
    wait(&mut w, 2);
    assert!(w.game.use_post(&w.loader, POST));
    assert_eq!(tether(&w, cow).unwrap().post, None);
    assert!(tend(&mut w, cow));
    assert!(tether(&w, cow).is_none());
    assert_eq!((leashes(&w), dropped(&w, "strata:leash")), (1, 0));
    empty_hand(&mut w);
    assert!(!tend(&mut w, cow), "nothing more to do with an empty hand");
}

#[test]
fn another_leash_in_hand_does_not_let_it_go() {
    let mut w = farm();
    fill(&mut w, [8, 64, 5], [8, 64, 5], "strata:oak_fence");
    let cow = led(&mut w);
    wait(&mut w, 5);
    assert!(!tend(&mut w, cow));
    assert!(tether(&w, cow).is_some(), "held");
    wait(&mut w, 5);
    assert!(w.game.use_post(&w.loader, POST));
    wait(&mut w, 5);
    assert!(!tend(&mut w, cow));
    assert_eq!(tether(&w, cow).unwrap().post, Some(POST), "tied");
    assert_eq!(leashes(&w), 1);
}

#[test]
fn no_end_of_an_animal_loses_or_doubles_the_leash() {
    let mut w = farm();
    let cow = led(&mut w);
    w.game.ecs.healths.get_mut(cow).unwrap().current = 0.0;
    wait(&mut w, 1);
    assert_eq!(leashes(&w), 2, "killed");
    let mut w = farm();
    let cow = led(&mut w);
    w.game.remove_mob(cow);
    assert_eq!(leashes(&w), 2, "eaten");
    let mut w = farm();
    let cow = led(&mut w);
    w.game.ecs.bodies.get_mut(cow).unwrap().position.x = 5000.5;
    wait(&mut w, 1);
    assert!(
        w.game.ecs.mobs.get(cow).is_none(),
        "its column is not there"
    );
    assert_eq!(leashes(&w), 2, "put away");
    let mut w = farm();
    let cow = led(&mut w);
    w.game.set_mode(GameMode::Spectator);
    wait(&mut w, 1);
    assert!(tether(&w, cow).is_none());
    assert_eq!(leashes(&w), 2, "in the hand of a spectator");
}

#[test]
fn a_creative_hand_gives_a_leash_that_leaves_nothing() {
    let mut w = farm();
    w.game.set_mode(GameMode::Creative);
    let cow = spawn(&mut w, "strata:cow", [8.5, 64.0, 6.5]);
    give(&mut w, "strata:leash", 1);
    assert!(tend(&mut w, cow));
    assert_eq!(leashes(&w), 1);
    w.game.remove_mob(cow);
    assert_eq!(leashes(&w), 1);
}

#[test]
fn the_save_keeps_the_leash_and_its_post() {
    for tied in [false, true] {
        let mut w = farm();
        fill(&mut w, [8, 64, 5], [8, 64, 5], "strata:oak_fence");
        let cow = led(&mut w);
        wait(&mut w, 2);
        if tied {
            assert!(w.game.use_post(&w.loader, POST));
        }
        let before = tether(&w, cow).unwrap();
        let (column, saved) = w.game.saved_mobs().remove(0);
        w.game.ecs.despawn(cow);
        w.loader.mobs.put(column, saved);
        w.game.wake_column_mobs(&mut w.loader, column);
        let (back, _) = w.game.ecs.mobs.iter().next().unwrap();
        assert_eq!(tether(&w, back), Some(before));
        wait(&mut w, 5);
        assert!(tether(&w, back).is_some());
        assert_eq!(leashes(&w), 1);
        // Taken off, the save forgets it.
        empty_hand(&mut w);
        assert!(tend(&mut w, back));
        let (_, saved) = w.game.saved_mobs().remove(0);
        assert!(
            !saved
                .data
                .0
                .keys()
                .any(|key| key.name().starts_with("leash"))
        );
    }
}

#[test]
fn a_gate_closes_a_pen_and_lets_a_led_animal_out() {
    let mut w = ranch(farm());
    let fence = |w: &mut World, from: [i32; 3], to: [i32; 3], links: &str| {
        fill(w, from, to, &format!("strata:oak_fence__{links}"));
    };
    fence(&mut w, [7, 64, 2], [9, 64, 2], "ew");
    fence(&mut w, [6, 64, 3], [6, 64, 5], "ns");
    fence(&mut w, [10, 64, 3], [10, 64, 5], "ns");
    for (x, z, links) in [(6, 2, "se"), (10, 2, "sw"), (6, 6, "ne"), (10, 6, "nw")] {
        fence(&mut w, [x, 64, z], [x, 64, z], links);
    }
    fence(&mut w, [7, 64, 6], [7, 64, 6], "ew");
    fence(&mut w, [9, 64, 6], [9, 64, 6], "ew");
    let gate = [8, 64, 6];
    fill(&mut w, gate, gate, "strata:oak_fence_gate");
    let cow = spawn(&mut w, "strata:cow", [8.5, 64.0, 4.5]);
    let chicken = spawn(&mut w, "strata:chicken", [8.0, 64.0, 3.8]);
    give(&mut w, "strata:leash", 1);
    place_body(&mut w, DVec3::new(8.5, 64.0, 8.0));
    assert!(tend(&mut w, cow), "over the gate");
    place_body(&mut w, DVec3::new(8.5, 64.0, 12.5));
    wait(&mut w, 400);
    let inside = |w: &World, mob| {
        let at = body(w, mob).position;
        (6.0..11.0).contains(&at.x) && (2.0..6.6).contains(&at.z)
    };
    assert!(inside(&w, cow) && inside(&w, chicken), "a closed gate");
    let at = BlockPos::new(gate[0], gate[1], gate[2]);
    place_body(&mut w, DVec3::new(8.5, 64.0, 8.5));
    wait(&mut w, 5);
    let World { game, loader, .. } = &mut w;
    assert!(!game.use_block(loader, at, [8, 8, 8]).is_empty());
    place_body(&mut w, DVec3::new(8.5, 64.0, 13.5));
    wait(&mut w, 200);
    assert!(!inside(&w, cow), "an open gate");
}

#[test]
fn what_is_no_livestock_takes_no_leash() {
    let mut w = farm();
    let zombie = spawn(&mut w, "strata:zombie", [8.5, 64.0, 6.5]);
    give(&mut w, "strata:leash", 1);
    assert!(!tend(&mut w, zombie));
    let id = item(&w, "strata:leash");
    let held = w.game.inventory().selected_stack().cloned();
    assert_eq!(held, Some(ItemStack::new(id, 1, &w.game.rules)));
}

#[test]
fn a_shy_one_stops_running_from_who_leads_it() {
    let mut w = farm();
    w.game.thinking = true;
    let runs = |w: &World, mob| crate::game::mind_tests::doing(w, mob) == "wary";
    for name in ["strata:rabbit", "strata:horse"] {
        let shy = spawn(&mut w, name, [8.5, 64.0, 6.5]);
        place_body(&mut w, DVec3::new(8.5, 64.0, 8.5));
        empty_hand(&mut w);
        let mut ran = false;
        for _ in 0..200 {
            wait(&mut w, 1);
            ran |= runs(&w, shy);
        }
        assert!(ran, "{name} from a stranger");
        let near = body(&w, shy).position + DVec3::Z;
        place_body(&mut w, near);
        give(&mut w, "strata:leash", 1);
        assert!(tend(&mut w, shy), "{name}");
        empty_hand(&mut w);
        for _ in 0..100 {
            wait(&mut w, 1);
            let begun = w.game.ecs.thoughts.get(shy).unwrap().moves.as_ref();
            let fresh = begun.is_none_or(|doing| doing.since + 5 > w.game.tick);
            assert!(fresh || !runs(&w, shy), "{name} from who leads it");
        }
        w.game.remove_mob(shy);
    }
}
