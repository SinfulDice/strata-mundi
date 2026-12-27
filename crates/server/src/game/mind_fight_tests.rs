//! Zombies after the player, over the real blocks and by the real rules of harm.

#![allow(clippy::unwrap_used)]

use super::mind_tests::{doing, minded, thoughts};
use super::mob_tests::{body, fill, spawn};
use super::tests::{World, wait};
use super::vitals_tests::place_body;
use super::*;
use strata_protocol::EntityAction;

fn health(w: &World, entity: Entity) -> f32 {
    w.game.ecs.healths.get(entity).unwrap().current
}

fn swings(w: &World, mob: Entity) -> bool {
    let acts = thoughts(w, mob).acts.as_ref();
    acts.is_some_and(|doing| doing.plan.swing.is_some())
}

/// Ticks at which the player lost health, the player held where they are.
fn blows(w: &mut World, ticks: u32) -> Vec<u32> {
    let (player, at) = (w.game.player, w.game.player_body().unwrap().position);
    let mut hurt = Vec::new();
    for tick in 0..ticks {
        let before = health(w, player);
        wait(w, 1);
        if health(w, player) < before - 1.0 {
            hurt.push(tick);
            w.game.ecs.healths.get_mut(player).unwrap().current = 20.0;
        }
        place_body(w, at);
        w.game.ecs.bodies.get_mut(player).unwrap().on_ground = true;
    }
    hurt
}

#[test]
fn a_zombie_goes_around_the_glass_and_strikes_at_its_pace() {
    let mut w = minded([8.5, 64.0, 2.5]);
    // A pocket of glass open towards the zombie: it sees the player, straight on is shut.
    fill(&mut w, [4, 64, 6], [12, 67, 6], "strata:glass");
    fill(&mut w, [4, 64, 6], [4, 67, 9], "strata:glass");
    fill(&mut w, [12, 64, 6], [12, 67, 9], "strata:glass");
    let zombie = spawn(&mut w, "strata:zombie", [8.5, 64.0, 8.5]);
    let hurt = blows(&mut w, 400);
    let distance = body(&w, zombie)
        .position
        .distance(DVec3::new(8.5, 64.0, 2.5));
    assert!(distance < 1.5, "{distance}");
    assert!((6..=16).contains(&hurt.len()), "{hurt:?}");
    let pace = hurt.windows(2).map(|pair| pair[1] - pair[0]);
    assert!(
        pace.clone().all(|apart| (22..=30).contains(&apart)),
        "{hurt:?}"
    );
}

#[test]
fn a_blow_shows_first_then_hurts_and_pushes_and_one_may_step_aside() {
    for aside in [false, true] {
        let mut w = minded([8.5, 64.0, 7.4]);
        let player = w.game.player;
        let zombie = spawn(&mut w, "strata:zombie", [8.5, 64.0, 8.5]);
        for _ in 0..40 {
            wait(&mut w, 1);
            if swings(&w, zombie) {
                break;
            }
        }
        assert!(swings(&w, zombie));
        let acts = |message: &ServerMessage| {
            matches!(
                message,
                ServerMessage::EntityActed {
                    action: EntityAction::Attack,
                    ..
                }
            )
        };
        assert!(w.game.take_messages().iter().any(acts));
        assert_eq!(health(&w, player), 20.0);
        if aside {
            place_body(&mut w, DVec3::new(8.5, 64.0, 5.0));
        }
        let before = w.game.player_body().unwrap().position;
        wait(&mut w, 8);
        assert_eq!(health(&w, player) < 20.0, !aside);
        if !aside {
            assert_eq!(health(&w, player), 16.0);
            let pushed = w.game.player_body().unwrap();
            let moved = pushed.position - before + pushed.velocity;
            assert!(moved.z < -0.1, "{moved}");
        }
    }
}

#[test]
fn it_does_not_strike_through_glass() {
    let mut w = minded([8.5, 64.0, 7.6]);
    fill(&mut w, [-16, 64, 8], [31, 66, 8], "strata:glass");
    let zombie = spawn(&mut w, "strata:zombie", [8.5, 64.0, 9.4]);
    assert!(blows(&mut w, 100).is_empty());
    assert_eq!(doing(&w, zombie), "hunt");
}

#[test]
fn a_target_dead_gone_or_in_creative_is_let_go() {
    let lost = |end: fn(&mut World)| {
        let mut w = minded([8.5, 64.0, 4.5]);
        let zombie = spawn(&mut w, "strata:zombie", [8.5, 64.0, 8.5]);
        wait(&mut w, 6);
        assert_eq!(doing(&w, zombie), "hunt");
        end(&mut w);
        wait(&mut w, 6);
        assert_ne!(doing(&w, zombie), "hunt");
        assert!(thoughts(&w, zombie).acts.is_none());
        wait(&mut w, 40);
    };
    lost(|w| w.game.ecs.healths.get_mut(w.game.player).unwrap().current = 0.0);
    lost(|w| w.game.remove_player());
    lost(|w| assert!(w.game.set_mode(GameMode::Creative)));
    lost(|w| assert!(w.game.set_mode(GameMode::Spectator)));
}
