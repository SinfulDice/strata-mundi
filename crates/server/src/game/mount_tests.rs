//! Riding a creature: getting on, driving, getting off, and all that ends a ride.

#![allow(clippy::unwrap_used)]

use super::mob_tests::{body, field_with, fill, spawn, state};
use super::mobs::raise_tests::{farm_of, tend};
use super::tests::{World, wait};
use super::vitals_tests::{health, place_body, set_health, walk};
use super::*;
use strata_core::physics::{Ford, MountDef, MoveInput, Terrain};
use strata_protocol::ServerMessage;

const SEAT: f64 = 0.8;

/// A farm where cows and wolves may be ridden.
fn stable(water: Ford) -> World {
    farm_of(field_with(|content| {
        for name in ["strata:cow", "strata:wolf"] {
            let kind = content.entities.key(&name.parse().unwrap()).unwrap();
            content.entities.get_mut(kind).unwrap().mount = Some(MountDef {
                seat: SEAT,
                trot: 0.5,
                aside: 0.3,
                charge: 0.5,
                step: 1.0,
                speed: None,
                jump: 1.25,
                places: Vec::new(),
                needs: None,
                water,
            });
        }
    }))
}

fn mounted(w: &mut World) -> Entity {
    let cow = spawn(w, "strata:cow", [8.5, 64.0, 6.5]);
    wait(w, 3);
    assert!(tend(w, cow));
    assert!(w.game.is_riding());
    w.game.take_messages();
    cow
}

fn feet(w: &World) -> DVec3 {
    w.game.player_body().unwrap().position
}

fn off(w: &World, mount: Entity) -> bool {
    !w.game.is_riding() && (w.game.ecs.mobs.get(mount)).is_none_or(|mob| mob.rider.is_none())
}

fn south() -> MoveInput {
    MoveInput {
        wish: [0.0, 1.0],
        yaw: std::f32::consts::PI,
        ..MoveInput::default()
    }
}

fn sneak(w: &mut World) {
    walk(w, MoveInput::default(), 1);
    let input = MoveInput {
        sneak: true,
        ..MoveInput::default()
    };
    walk(w, input, 1);
}

#[test]
fn a_blow_from_the_saddle_is_never_critical() {
    let mut w = stable(Ford::Swims);
    let cow = mounted(&mut w);
    let other = spawn(&mut w, "strata:zombie", [10.5, 64.0, 6.5]);
    walk(&mut w, MoveInput::default(), 2);
    let leap = |w: &mut World| {
        w.game.ecs.bodies.get_mut(cow).unwrap().velocity.y = 6.0;
        walk(w, MoveInput::default(), 8);
        w.game.player_body().unwrap().velocity.y < 0.0
    };
    for in_the_air in [false, true] {
        assert_eq!(in_the_air, in_the_air && leap(&mut w));
        wait(&mut w, 20 * u32::from(!in_the_air));
        w.game.take_messages();
        assert!(w.game.is_riding());
        w.game.strike(other, false);
        let blow = w.game.take_messages().into_iter().find_map(|m| match m {
            ServerMessage::Struck(blow) => Some(blow),
            _ => None,
        });
        assert!(!blow.unwrap().critical, "in the air: {in_the_air}");
    }
}

#[test]
fn a_crowd_moves_a_ridden_one_no_more_than_a_player() {
    let mut w = stable(Ford::Swims);
    let cow = mounted(&mut w);
    for side in [-0.4, -0.2, 0.2, 0.4] {
        spawn(&mut w, "strata:cow", [8.0, 64.0, 6.5 + side]);
    }
    wait(&mut w, 1);
    w.game.ecs.bodies.get_mut(cow).unwrap().velocity = DVec3::ZERO;
    w.game.part_crowds();
    let pushed = body(&w, cow).velocity.length();
    assert!(pushed > 0.0 && pushed <= 0.5 + 1e-9, "{pushed}");
}

#[test]
fn the_rider_drives_and_gets_off_beside() {
    let mut w = stable(Ford::Swims);
    let cow = mounted(&mut w);
    walk(&mut w, south(), 40);
    let at = body(&w, cow).position;
    assert!(at.z > 8.5, "{at}");
    assert!((feet(&w) - at - DVec3::Y * SEAT).length() < 1e-9);
    sneak(&mut w);
    assert!(off(&w, cow));
    let away = feet(&w) - body(&w, cow).position;
    assert!(away.y.abs() < 1e-6 && away.length() > 0.7 && away.length() < 1.2);
    let messages = w.game.take_messages();
    assert!(messages.contains(&ServerMessage::Mounted(None)));
}

#[test]
fn its_mind_waits_while_it_is_ridden_and_a_silent_rider_stays_on() {
    let mut w = stable(Ford::Swims);
    w.game.thinking = true;
    let cow = mounted(&mut w);
    let from = body(&w, cow).position;
    wait(&mut w, 200);
    assert!(body(&w, cow).position.distance(from) < 0.1);
    assert!(w.game.is_riding());
}

#[test]
fn a_wild_one_and_a_young_one_carry_nobody() {
    let mut w = stable(Ford::Swims);
    let wolf = spawn(&mut w, "strata:wolf", [8.5, 64.0, 6.5]);
    w.game.take_messages();
    assert!(!tend(&mut w, wolf));
    let said = w.game.take_messages();
    let wild = |m: &ServerMessage| matches!(m, ServerMessage::Notice(n) if n.key == "mount-wild");
    assert!(said.iter().any(wild));
    w.game.ecs.mobs.get_mut(wolf).unwrap().rearing.tame = true;
    assert!(tend(&mut w, wolf));
    assert!(w.game.is_riding(), "before sitting");
    let mut w = stable(Ford::Swims);
    let calf = spawn(&mut w, "strata:cow", [8.5, 64.0, 6.5]);
    assert!(w.game.make_young(calf));
    assert!(!tend(&mut w, calf) && !w.game.is_riding());
}

#[test]
fn a_low_ceiling_leaves_no_room_for_a_rider() {
    let mut w = stable(Ford::Swims);
    fill(&mut w, [6, 66, 4], [10, 66, 7], "strata:stone");
    let cow = spawn(&mut w, "strata:cow", [8.5, 64.0, 6.5]);
    assert!(!tend(&mut w, cow));
    assert!(off(&w, cow));
}

#[test]
fn whatever_ends_the_ride_leaves_the_player_in_a_free_place() {
    type End = fn(&mut World, Entity);
    let ends: [(&str, End); 6] = [
        ("killed", |w, cow| {
            w.game.ecs.healths.get_mut(cow).unwrap().current = 0.0;
        }),
        ("taken away", |w, cow| w.game.remove_mob(cow)),
        ("unloaded", |w, cow| {
            w.game.ecs.bodies.get_mut(cow).unwrap().position.x = 5000.5;
        }),
        ("spectator", |w, _| {
            w.game.set_mode(GameMode::Spectator);
        }),
        ("creative teleport", |w, _| {
            w.game.set_mode(GameMode::Creative);
            assert!(w.game.teleport([1.5, 70.0, 1.5]));
        }),
        ("dead", |w, _| set_health(w, 0.0)),
    ];
    for (name, end) in ends {
        let mut w = stable(Ford::Swims);
        let cow = mounted(&mut w);
        end(&mut w, cow);
        wait(&mut w, 1);
        assert!(off(&w, cow), "{name}");
        let aabb = w.game.player_body().unwrap().aabb();
        let terrain = w.game.terrain(&w.loader);
        assert!(name == "unloaded" || !aabb.collides(&|x, y, z| terrain.shape(x, y, z)));
    }
}

#[test]
fn between_walls_one_gets_off_where_the_mount_stands_and_never_into_lava() {
    let mut w = stable(Ford::Swims);
    let cow = mounted(&mut w);
    let at = body(&w, cow).position;
    fill(&mut w, [7, 64, 5], [9, 67, 5], "strata:stone");
    fill(&mut w, [7, 64, 7], [9, 67, 7], "strata:stone");
    fill(&mut w, [7, 64, 6], [7, 67, 6], "strata:stone");
    fill(&mut w, [9, 64, 6], [9, 67, 6], "strata:stone");
    sneak(&mut w);
    assert!(off(&w, cow));
    assert!(feet(&w).distance(at) < 0.1);
    let mut w = stable(Ford::Swims);
    let cow = mounted(&mut w);
    // It faces north: east is its right, where one gets off first.
    fill(&mut w, [9, 63, 4], [11, 63, 8], "strata:lava");
    sneak(&mut w);
    assert!(off(&w, cow));
    assert!(feet(&w).x < 8.0, "{}", feet(&w));
}

#[test]
fn some_swim_with_their_rider_and_some_throw_them() {
    for water in [Ford::Swims, Ford::Throws] {
        let mut w = stable(water);
        fill(&mut w, [4, 54, 8], [13, 63, 15], "strata:water");
        let cow = mounted(&mut w);
        walk(&mut w, south(), 60);
        assert_eq!(w.game.is_riding(), water == Ford::Swims);
        assert_eq!(off(&w, cow), water == Ford::Throws);
    }
}

#[test]
fn the_mount_falls_and_not_its_rider() {
    let mut w = stable(Ford::Swims);
    let cow = mounted(&mut w);
    w.game.ecs.bodies.get_mut(cow).unwrap().position.y = 72.0;
    let whole = w.game.ecs.healths.get(cow).unwrap().current;
    let mine = health(&w);
    walk(&mut w, MoveInput::default(), 40);
    assert!(w.game.is_riding());
    assert!(w.game.ecs.healths.get(cow).unwrap().current < whole);
    assert_eq!(health(&w), mine);
}

#[test]
fn a_save_brings_the_rider_back_in_the_saddle() {
    let mut w = stable(Ford::Swims);
    let cow = mounted(&mut w);
    let (column, saved) = w.game.saved_mobs().remove(0);
    let seated = w.game.saved_body().unwrap();
    // The world opens again: the player first, then the columns.
    w.game.remove_mob(cow);
    place_body(&mut w, seated.position);
    wait(&mut w, 10);
    w.loader.mobs.put(column, saved);
    w.game.wake_column_mobs(&mut w.loader, column);
    assert!(w.game.is_riding());
    let mount = *w.game.ecs.mounts.get(w.game.player).unwrap();
    assert!(state(&w, mount).rider.is_some());
    sneak(&mut w);
    let (_, saved) = w.game.saved_mobs().remove(0);
    assert!(!saved.data.0.keys().any(|key| key.name() == "ridden"));
}

#[test]
fn a_rider_neither_boards_a_boat_nor_sits_nor_climbs_on_another() {
    let mut w = stable(Ford::Swims);
    let cow = mounted(&mut w);
    let other = spawn(&mut w, "strata:cow", [9.9, 64.0, 6.5]);
    assert!(!tend(&mut w, other));
    assert!(!tend(&mut w, cow));
    assert_eq!(w.game.ecs.mounts.get(w.game.player), Some(&cow));
    let taken = state(&w, cow).tether;
    assert_eq!(taken, None);
}
