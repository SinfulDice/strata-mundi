//! Blows, harm, death, and what the client hears of the creatures.

#![allow(clippy::unwrap_used)]

use super::combat_tests::strike;
use super::mob_tests::{EAST, body, field, spawn, state, want};
use super::tests::{World, wait};
use super::vitals_tests::{place_body, put_block};
use super::*;
use crate::ecs::MoveIntent;
use strata_core::content::Face;
use strata_protocol::{EntityAction, GameMode, NetEntity, Posture};

/// `field`, a survival player on the ground looking north at what stands two blocks away.
pub(super) fn arena() -> World {
    let mut w = field();
    w.game.set_mode(GameMode::Survival);
    place_body(&mut w, DVec3::new(8.5, 64.0, 8.5));
    wait(&mut w, 5);
    w.game.take_messages();
    w
}

pub(super) fn health(w: &World, mob: Entity) -> f32 {
    w.game.ecs.healths.get(mob).unwrap().current
}

#[test]
fn a_blow_hurts_pushes_and_the_last_one_gives_experience() {
    let mut w = arena();
    let cow = spawn(&mut w, "strata:cow", [8.5, 64.0, 6.0]);
    wait(&mut w, 1);
    w.game.take_messages();
    let far = spawn(&mut w, "strata:cow", [8.5, 64.0, -1.5]);
    assert!(strike(&mut w, far).is_none(), "out of reach");
    wait(&mut w, 3);
    assert!(strike(&mut w, cow).is_some());
    assert_eq!(health(&w, cow), 9.0);
    wait(&mut w, 15);
    assert!(body(&w, cow).position.z < 5.0, "pushed away");
    let id = cow.net();
    let mut said = Vec::new();
    for _ in 0..30 {
        let beside = body(&w, cow).position + DVec3::Z * 2.0;
        place_body(&mut w, beside);
        w.game.attack_entity(&w.loader, id);
        wait(&mut w, 12);
        said.extend(w.game.take_messages());
        if w.game.ecs.mobs.get(cow).is_none() {
            break;
        }
    }
    let acted = |action| {
        let wanted = ServerMessage::EntityActed { id, action };
        said.iter().position(|message| *message == wanted)
    };
    let gone = ServerMessage::EntityRemoved(id);
    let gone = said.iter().filter(|m| **m == gone).count();
    assert!(acted(EntityAction::Hurt) < acted(EntityAction::Die));
    assert_eq!(gone, 1);
    let kills = strata_core::survival::engine("mob_kills");
    assert_eq!(w.game.statistics().get(&kills), 1);
    let orbs: u32 = w.game.ecs.orbs.iter().map(|(_, orb)| orb.points).sum();
    let gained = w.game.experience(w.game.player).points + orbs;
    assert!((1..=3).contains(&gained), "{gained}");
}

#[test]
fn dying_alone_gives_nothing() {
    let mut w = arena();
    let cow = spawn(&mut w, "strata:cow", [2.5, 100.0, 2.5]);
    wait(&mut w, 80);
    assert!(w.game.ecs.mobs.get(cow).is_none());
    assert_eq!(w.game.ecs.orbs.len(), 0);
}

#[test]
fn lava_burns_water_drowns_and_air_smothers_a_fish() {
    let mut w = field();
    for x in 2..=3 {
        for z in 2..=3 {
            put_block(&mut w, BlockPos::new(x, 63, z), "strata:lava");
        }
    }
    let burnt = spawn(&mut w, "strata:zombie", [3.0, 63.0, 3.0]);
    // Under a lid, so that it cannot float.
    for (x, z) in (10..=11).flat_map(|x| (10..=11).map(move |z| (x, z))) {
        put_block(&mut w, BlockPos::new(x, 62, z), "strata:water");
        put_block(&mut w, BlockPos::new(x, 61, z), "strata:water");
    }
    let drowned = spawn(&mut w, "strata:cow", [11.0, 61.0, 11.0]);
    let zombie = spawn(&mut w, "strata:zombie", [11.0, 61.0, 11.0]);
    let fish = spawn(&mut w, "test:fish", [6.5, 64.0, 6.5]);
    wait(&mut w, 30);
    assert!(health(&w, burnt) < 20.0);
    assert_eq!(health(&w, fish), 10.0, "it holds on for two seconds");
    wait(&mut w, 40);
    assert!(health(&w, fish) < 10.0);
    assert_eq!(health(&w, drowned), 10.0);
    wait(&mut w, 270);
    assert!(health(&w, drowned) < 10.0);
    assert_eq!(health(&w, zombie), 20.0, "it needs no air");
}

#[test]
fn no_block_is_put_where_one_stands_and_a_young_one_leaves_more_room() {
    let mut w = arena();
    let zombie = spawn(&mut w, "strata:zombie", [8.5, 64.0, 6.5]);
    let stone = super::tests::block(&w.content, "strata:stone");
    let on = BlockPos::new(8, 64, 6);
    assert!(w.game.blocks_a_player(on, stone));
    let above = on.neighbour(Face::Up);
    assert!(w.game.blocks_a_player(above, stone));
    w.game.resize_mob(zombie, 0.5);
    assert!(!w.game.blocks_a_player(above, stone));
    assert!((body(&w, zombie).aabb().max.y - 64.975).abs() < 1e-6);
}

pub(super) fn about(w: &mut World, id: NetEntity) -> Vec<ServerMessage> {
    let all = w.game.take_messages().into_iter();
    all.filter(|message| match message {
        ServerMessage::EntitySpawned(state) => state.id == id,
        ServerMessage::EntityMoved { id: of, .. }
        | ServerMessage::EntityLooked { id: of, .. }
        | ServerMessage::EntityPosed { id: of, .. }
        | ServerMessage::EntityActed { id: of, .. }
        | ServerMessage::EntityRemoved(of) => *of == id,
        _ => false,
    })
    .collect()
}

#[test]
fn the_client_hears_of_what_changes_and_of_who_is_in_range_only() {
    let mut w = arena();
    let cow = spawn(&mut w, "strata:cow", [2.5, 64.0, 8.5]);
    let id = cow.net();
    wait(&mut w, 1);
    assert!(matches!(
        about(&mut w, id)[..],
        [ServerMessage::EntitySpawned(state)] if state.scale == 1.0
    ));
    wait(&mut w, 20);
    assert!(
        about(&mut w, id).is_empty(),
        "nothing moves, nothing is said"
    );
    w.game.resize_mob(cow, 0.5);
    let look = MoveIntent {
        look: Some([1.0, 0.2]),
        ..MoveIntent::default()
    };
    want(&mut w, cow, look);
    wait(&mut w, 2);
    let said = about(&mut w, id);
    assert!(said.contains(&ServerMessage::EntityLooked {
        id,
        yaw: 1.0,
        pitch: 0.2
    }));
    assert!(said.contains(&ServerMessage::EntityPosed {
        id,
        posture: Posture::Standing,
        scale: 0.5
    }));
    assert_eq!(said.len(), 2);
    let rest = MoveIntent {
        rest: Some(Posture::Lying),
        ..MoveIntent::default()
    };
    want(&mut w, cow, rest);
    wait(&mut w, 2);
    let said = about(&mut w, id);
    assert!(said.iter().any(|m| matches!(
        m,
        ServerMessage::EntityPosed {
            posture: Posture::Lying,
            ..
        }
    )));

    // Two columns of view: 32 blocks, 8 more before it is forgotten.
    let go = |w: &mut World, x: f64| {
        place_body(w, DVec3::new(x, 64.0, 8.5));
        wait(w, 1);
        about(w, id)
    };
    assert!(go(&mut w, -14.0).is_empty());
    w.game.ecs.bodies.get_mut(cow).unwrap().position.x = 22.0;
    let said = go(&mut w, -14.0);
    assert!(matches!(said[..], [ServerMessage::EntityMoved { .. }]));
    w.game.ecs.bodies.get_mut(cow).unwrap().position.x = 28.0;
    assert_eq!(go(&mut w, -14.0), [ServerMessage::EntityRemoved(id)]);
    want(&mut w, cow, EAST);
    wait(&mut w, 5);
    assert!(about(&mut w, id).is_empty(), "nobody is told");
    let said = go(&mut w, 8.0);
    assert!(matches!(
        said[..],
        [ServerMessage::EntitySpawned(state)] if state.scale == 0.5
    ));
    assert!(state(&w, cow).shown.is_some());
}
