//! Who may hurt whom, and what a hand that holds food changes.

use super::raise_tests::{give, ranch, tend};
use crate::ecs::Entity;
use crate::game::GameMode;
use crate::game::mind_tests::doing;
use crate::game::mob_tests::{body, field, field_with, fill, spawn, state};
use crate::game::tests::{World, wait};
use crate::game::vitals_tests::place_body;
use glam::DVec3;
use std::sync::Arc;
use strata_core::companion::Order;
use strata_core::content::Content;
use strata_core::mind::Mind;

fn health(w: &World, entity: Entity) -> f32 {
    w.game.ecs.healths.get(entity).map_or(0.0, |h| h.current)
}

/// A pen of 3 blocks by 3 around (8.5, 8.5).
fn pen(w: &mut World) {
    for (from, to, links) in [
        ([7, 6], [9, 6], "ew"),
        ([7, 10], [9, 10], "ew"),
        ([6, 7], [6, 9], "ns"),
        ([10, 7], [10, 9], "ns"),
        ([6, 6], [6, 6], "se"),
        ([10, 6], [10, 6], "sw"),
        ([6, 10], [6, 10], "ne"),
        ([10, 10], [10, 10], "nw"),
    ] {
        let block = format!("strata:oak_fence__{links}");
        fill(w, [from[0], 64, from[1]], [to[0], 64, to[1]], &block);
    }
}

#[test]
fn a_starving_wolf_does_not_bite_through_a_fence() {
    for prey in ["strata:sheep", "strata:rabbit", "strata:chicken"] {
        for closed in [true, false] {
            let mut w = ranch(field());
            place_body(&mut w, DVec3::new(-12.5, 64.0, -12.5));
            if closed {
                pen(&mut w);
            }
            let caught = spawn(&mut w, prey, [8.5, 64.0, 8.5]);
            let full = health(&w, caught);
            for x in [3.5, 13.5] {
                let wolf = spawn(&mut w, "strata:wolf", [x, 64.0, 8.5]);
                w.game.ecs.mobs.get_mut(wolf).unwrap().sated_until = 0;
            }
            wait(&mut w, 600);
            assert_eq!(health(&w, caught) == full, closed, "{prey}, {closed}");
        }
    }
}

#[test]
fn a_zombie_and_the_player_strike_over_a_fence_but_not_through_two() {
    for high in [64, 65] {
        let mut w = ranch(field());
        w.game.monsters = true;
        place_body(&mut w, DVec3::new(8.5, 64.0, 8.05));
        fill(&mut w, [-16, 64, 8], [31, high, 8], "strata:oak_fence__ew");
        let zombie = spawn(&mut w, "strata:zombie", [8.5, 64.0, 8.95]);
        let player = w.game.player;
        for _ in 0..100 {
            wait(&mut w, 1);
            place_body(&mut w, DVec3::new(8.5, 64.0, 8.05));
        }
        assert_eq!(health(&w, player) < 20.0, high == 64, "{high}");
        let strikes = w.game.attack_entity(&w.loader, zombie.net());
        assert!(strikes || high == 65);
    }
}

#[test]
fn a_rabbit_comes_to_who_feeds_it_and_flees_the_others() {
    let mut w = ranch(field());
    place_body(&mut w, DVec3::new(8.5, 64.0, 8.5));
    give(&mut w, "strata:fern", 5);
    let rabbit = spawn(&mut w, "strata:rabbit", [8.5, 64.0, 13.5]);
    let away = |w: &World| {
        let player = w.game.player_body().unwrap().position;
        body(w, rabbit).position.distance(player)
    };
    for _ in 0..100 {
        wait(&mut w, 1);
        assert_ne!(doing(&w, rabbit), "wary");
    }
    assert!(away(&w) < 3.5, "{}", away(&w));
    assert!(tend(&mut w, rabbit));
    w.game
        .with_inventory(|inventory, _| *inventory.selected_slot_mut() = None);
    let mut fled = false;
    for _ in 0..100 {
        wait(&mut w, 1);
        fled |= doing(&w, rabbit) == "wary";
    }
    assert!(fled);
}

/// Wolves of a pack that made the player their prey.
fn man_eaters(content: &mut Content) {
    let name = "strata:wolf".parse().unwrap();
    for (_, id, entity) in content.entities.iter_mut() {
        if *id == name {
            let mut mind = Mind::clone(entity.mind.as_ref().unwrap());
            mind.player.prey = true;
            entity.mind = Some(Arc::new(mind));
        }
    }
}

#[test]
fn a_player_hunted_by_a_pack_dies_and_is_not_eaten_away() {
    let mut w = ranch(field_with(man_eaters));
    place_body(&mut w, DVec3::new(8.5, 64.0, 8.5));
    let wolf = spawn(&mut w, "strata:wolf", [8.5, 64.0, 6.5]);
    w.game.ecs.mobs.get_mut(wolf).unwrap().sated_until = 0;
    let player = w.game.player;
    w.game.ecs.healths.get_mut(player).unwrap().current = 1.0;
    wait(&mut w, 200);
    assert!(w.game.is_dead());
    assert!(w.game.player_body().is_some());
}

#[test]
fn a_meal_refused_for_want_of_room_gives_no_order() {
    let mut w = ranch(field());
    w.game.thinking = false;
    place_body(&mut w, DVec3::new(8.5, 64.0, 8.5));
    let wolf = spawn(&mut w, "strata:wolf", [8.5, 64.0, 6.5]);
    w.game.give_owner(wolf);
    for x in 0..12 {
        spawn(&mut w, "strata:wolf", [f64::from(x) + 0.5, 64.0, 14.5]);
    }
    give(&mut w, "strata:mutton", 3);
    assert!(!tend(&mut w, wolf));
    assert_eq!(w.game.order_of(wolf), Order::Follow);
    assert_eq!(w.game.held_stack_count(), Some(3));
    w.game
        .with_inventory(|inventory, _| *inventory.selected_slot_mut() = None);
    assert!(tend(&mut w, wolf));
    assert_eq!(w.game.order_of(wolf), Order::Stay);
}

#[test]
fn a_wolf_fed_once_is_still_a_foe_when_it_bites_but_no_game() {
    let mut w = ranch(field());
    w.game.set_mode(GameMode::Creative);
    let player = w.game.player;
    let pet = spawn(&mut w, "strata:wolf", [10.5, 64.0, 6.5]);
    w.game.give_owner(pet);
    let fed = spawn(&mut w, "strata:wolf", [8.5, 64.0, 6.5]);
    w.game.ecs.mobs.get_mut(fed).unwrap().keep();
    assert!(state(&w, fed).is_kept());
    w.game.note_foe(fed, player);
    assert!(
        !w.game.is_foe_of(pet, fed),
        "the owner struck one that is raised"
    );
    w.game.note_foe(player, fed);
    assert!(w.game.is_foe_of(pet, fed));
    let own = spawn(&mut w, "strata:wolf", [6.5, 64.0, 6.5]);
    w.game.give_owner(own);
    w.game.note_foe(player, own);
    assert!(!w.game.is_foe_of(pet, own));
}
