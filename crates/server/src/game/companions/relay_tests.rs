//! Several of the same role together: none makes the others' help last for ever.

use super::order_tests::{ask, camp, health};
use super::species_tests::tamed;
use crate::ecs::Entity;
use crate::game::mob_tests::spawn;
use crate::game::tests::{World, wait};
use strata_core::companion::Order;
use strata_core::survival::engine;

const HALF_A_MINUTE: u32 = 600;

fn is_healed(w: &World, one: Entity) -> bool {
    let healing = engine("healing");
    let effects = w.game.ecs.effects.get(one).unwrap();
    effects.0.iter().any(|one| one.effect == healing)
}

fn hurt(w: &mut World, one: Entity) {
    w.game.ecs.healths.get_mut(one).unwrap().current = 5.0;
}

/// Ticks of half a minute the owner, always hurt, is under a song.
fn sung(parrots: u32) -> u32 {
    let mut w = camp();
    for x in 0..parrots {
        tamed(&mut w, "strata:parrot", [6.5 + f64::from(x), 64.0, 6.5]);
    }
    let player = w.game.player;
    let mut ticks = 0;
    for _ in 0..HALF_A_MINUTE {
        hurt(&mut w, player);
        wait(&mut w, 1);
        ticks += u32::from(is_healed(&w, player));
    }
    ticks
}

#[test]
fn three_parrots_do_not_take_turns_to_heal_without_a_stop() {
    let (one, three) = (sung(1), sung(3));
    assert!(one >= 140, "{one}");
    assert!(three <= 260 && three <= one + 80, "{three} against {one}");
}

/// Ticks of half a minute a zombie is drawn away from the owner.
fn provoked(tortoises: u32) -> u32 {
    let mut w = camp();
    for x in 0..tortoises {
        let at = [6.5 + 2.0 * f64::from(x), 64.0, 5.5];
        tamed(&mut w, "strata:giant_tortoise", at);
    }
    let zombie = spawn(&mut w, "strata:zombie", [8.5, 64.0, 2.5]);
    let player = w.game.player;
    let mut ticks = 0;
    for tick in 0..HALF_A_MINUTE {
        if tick % 40 == 0 {
            w.game.offend(zombie, player);
        }
        for one in [player, zombie] {
            let health = w.game.ecs.healths.get_mut(one).unwrap();
            health.current = health.max;
        }
        wait(&mut w, 1);
        let thoughts = w.game.ecs.thoughts.get(zombie).unwrap();
        ticks += u32::from(thoughts.provoker(w.game.tick).is_some());
    }
    ticks
}

#[test]
fn three_tortoises_do_not_take_turns_to_provoke_without_a_stop() {
    let (one, three) = (provoked(1), provoked(3));
    assert!(one >= 200, "{one}");
    assert!(three <= 370 && three <= one + 120, "{three} against {one}");
}

#[test]
fn a_parrot_seated_or_too_young_heals_nobody() {
    for young in [false, true] {
        let mut w = camp();
        let parrot = tamed(&mut w, "strata:parrot", [8.5, 64.0, 6.5]);
        match young {
            true => assert!(w.game.make_young(parrot)),
            false => ask(&mut w, Some(parrot), Order::Stay, None),
        }
        let player = w.game.player;
        for _ in 0..200 {
            hurt(&mut w, player);
            wait(&mut w, 1);
            assert!(!is_healed(&w, player), "young: {young}");
        }
        assert!(health(&w, player) < 7.0);
    }
}
