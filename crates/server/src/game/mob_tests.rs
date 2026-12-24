//! How creatures move: the physics is the player's, at the speeds of their species.

#![allow(clippy::unwrap_used)]

use super::tests::{World, block, wait, world_with};
use super::vitals_tests::put_block;
use super::*;
use crate::ecs::{Mob, MoveIntent};
use glam::DVec2;
use strata_core::chunk::Column;
use strata_core::content::{Breathes, Climbs, Content, MobDef, Movement, PathDef};
use strata_core::coords::ColumnPos;
use strata_core::physics::BoxSize;
use strata_protocol::Posture;

/// Three columns by three of flat stone (top at y = 64) around the player, far from the
/// creatures. The game's own species, a fish and a bat.
/// Searches of ways run within the tick, so that every test always goes the same.
pub(super) fn field() -> World {
    let mut w = world_with(|content| {
        species(content, "test:spider", (1.4, 0.9), |mob| MobDef {
            eyes: 0.6,
            path: PathDef {
                climbs: Climbs::Walls,
                ..mob.path
            },
            ..mob
        });
        species(content, "test:guest", (0.6, 1.8), |mob| MobDef {
            path: PathDef {
                doors: Some(1.0),
                climbs: Climbs::Ladders,
                ..mob.path
            },
            ..mob
        });
        species(content, "test:fish", (0.5, 0.4), |mob| MobDef {
            movement: Movement::Water,
            breathes: Breathes::Water,
            breath: 2.0,
            eyes: 0.2,
            swim: 3.0,
            ..mob
        });
        species(content, "test:bat", (0.5, 0.5), |mob| MobDef {
            movement: Movement::Air,
            eyes: 0.3,
            fly: 5.0,
            ..mob
        });
    });
    let stone = block(&w.content, "strata:stone");
    for (cx, cz) in (-1..=1).flat_map(|x| (-1..=1).map(move |z| (x, z))) {
        let mut column = Column::empty(ColumnPos { x: cx, z: cz });
        for (x, y, z) in
            (0..16).flat_map(|x| (50..64).flat_map(move |y| (0..16).map(move |z| (x, y, z))))
        {
            column.set(x, y, z, stone);
        }
        w.loader.insert(column);
    }
    w.game.paths.inline = true;
    w.game.teleport([-12.5, 90.0, -12.5]);
    wait(&mut w, 1);
    w.game.take_messages();
    w
}

fn species(
    content: &mut Content,
    name: &str,
    (width, height): (f64, f64),
    edit: impl Fn(MobDef) -> MobDef,
) {
    let cow = "strata:cow".parse().unwrap();
    let mut kind = content.entities.by_identifier(&cow).unwrap().clone();
    kind.mob = kind.mob.map(edit);
    kind.size = BoxSize { width, height };
    content
        .entities
        .insert(name.parse().unwrap(), kind)
        .unwrap();
}

pub(super) fn spawn(w: &mut World, name: &str, at: [f64; 3]) -> Entity {
    let kind = w.content.entities.key(&name.parse().unwrap()).unwrap();
    w.game.spawn_mob(kind, DVec3::from(at), 0.0).unwrap()
}

pub(super) fn body(w: &World, mob: Entity) -> Body {
    *w.game.ecs.bodies.get(mob).unwrap()
}

pub(super) fn state(w: &World, mob: Entity) -> &Mob {
    w.game.ecs.mobs.get(mob).unwrap()
}

pub(super) fn want(w: &mut World, mob: Entity, intent: MoveIntent) {
    w.game.ecs.intents.insert(mob, intent);
}

pub(super) const EAST: MoveIntent = MoveIntent {
    heading: DVec2::X,
    run: false,
    rise: 0.0,
    jump: false,
    look: None,
    rest: None,
};

pub(super) fn fill(w: &mut World, from: [i32; 3], to: [i32; 3], name: &str) {
    for x in from[0]..=to[0] {
        for y in from[1]..=to[1] {
            for z in from[2]..=to[2] {
                put_block(w, BlockPos::new(x, y, z), name);
            }
        }
    }
}

#[test]
fn it_walks_and_runs_at_the_speeds_of_its_species_and_faces_its_way() {
    let mut w = field();
    let cow = spawn(&mut w, "strata:cow", [0.5, 64.0, 8.5]);
    want(&mut w, cow, EAST);
    wait(&mut w, 20);
    let started = body(&w, cow).position.x;
    wait(&mut w, 40);
    let walked = body(&w, cow).position.x - started;
    assert!(
        (walked - 3.2).abs() < 0.05,
        "1.6 blocks per second: {walked}"
    );
    let yaw = state(&w, cow).yaw;
    assert!((yaw - std::f32::consts::FRAC_PI_2).abs() < 1e-3, "{yaw}");
    let running = MoveIntent { run: true, ..EAST };
    want(&mut w, cow, running);
    wait(&mut w, 10);
    let started = body(&w, cow).position.x;
    wait(&mut w, 20);
    assert!((body(&w, cow).position.x - started - 4.6).abs() < 0.05);
    want(&mut w, cow, MoveIntent::default());
    wait(&mut w, 20);
    let stopped = body(&w, cow).position;
    wait(&mut w, 20);
    assert!(body(&w, cow).position.distance(stopped) < 1e-3);
}

#[test]
fn it_climbs_blocks_and_stairs_but_no_fence_and_no_closed_door() {
    let mut w = field();
    // One lane each: a step of one block, a staircase of half blocks, a fence, a wall of
    // two blocks, a door.
    fill(&mut w, [4, 64, 0], [6, 64, 1], "strata:stone");
    for (x, y, name) in [
        (4, 64, "strata:stone_slab"),
        (5, 64, "strata:stone"),
        (6, 65, "strata:stone_slab"),
        (6, 64, "strata:stone"),
        (7, 65, "strata:stone"),
        (7, 64, "strata:stone"),
    ] {
        fill(&mut w, [x, y, 3], [x, y, 4], name);
    }
    fill(&mut w, [4, 64, 6], [4, 64, 8], "strata:oak_fence");
    fill(&mut w, [4, 64, 10], [4, 65, 12], "strata:stone");
    let lane = |w: &mut World, z: f64| {
        let cow = spawn(w, "strata:cow", [2.0, 64.0, z]);
        want(w, cow, EAST);
        cow
    };
    let cows = [1.0, 4.0, 7.5, 11.5].map(|z| lane(&mut w, z));
    let mut highest = [0.0_f64; 4];
    for _ in 0..80 {
        wait(&mut w, 1);
        for (most, &cow) in highest.iter_mut().zip(&cows) {
            *most = most.max(body(&w, cow).position.y);
        }
    }
    let reached = cows.map(|cow| body(&w, cow).position.x);
    assert!(reached[0] > 7.0 && highest[0] >= 65.0, "one block");
    assert!(reached[1] > 7.0 && highest[1] >= 66.0, "stairs");
    assert!(highest[1] < 66.01, "without jumping");
    assert!(reached[2] < 4.0, "no fence: {reached:?}");
    assert!(reached[3] < 4.0, "no wall: {reached:?}");
}

#[test]
fn it_falls_hurts_itself_and_dies_of_a_long_fall() {
    let mut w = field();
    let low = spawn(&mut w, "strata:cow", [0.5, 66.5, 0.5]);
    let high = spawn(&mut w, "strata:cow", [4.5, 71.0, 0.5]);
    let deadly = spawn(&mut w, "strata:cow", [8.5, 90.0, 0.5]);
    wait(&mut w, 8);
    assert_eq!(state(&w, deadly).posture, Posture::Airborne);
    wait(&mut w, 40);
    let health = |mob| w.game.ecs.healths.get(mob).map(|h| h.current);
    assert_eq!(health(low), Some(10.0));
    assert_eq!(health(high), Some(6.0), "7 blocks, 3 of them safe");
    assert_eq!(health(deadly), None, "gone");
    assert_eq!(state(&w, high).posture, Posture::Standing);
}

fn pool(w: &mut World) {
    fill(w, [0, 58, 0], [12, 63, 12], "strata:water");
}

#[test]
fn in_water_a_cow_floats_a_zombie_walks_on_the_bottom_and_a_fish_goes_where_it_wants() {
    let mut w = field();
    pool(&mut w);
    let cow = spawn(&mut w, "strata:cow", [3.5, 59.0, 3.5]);
    let zombie = spawn(&mut w, "strata:zombie", [6.5, 62.0, 6.5]);
    let fish = spawn(&mut w, "test:fish", [9.5, 60.0, 9.5]);
    wait(&mut w, 200);
    let height = body(&w, cow).position.y;
    for _ in 0..40 {
        wait(&mut w, 1);
        assert_eq!(state(&w, cow).posture, Posture::Swimming);
        let moved = body(&w, cow).position.y - height;
        assert!(moved.abs() < 0.01, "it lies still on the water: {moved}");
    }
    assert!((body(&w, zombie).position.y - 58.0).abs() < 1e-6);
    let still = body(&w, fish).position;
    assert!(still.distance(DVec3::new(9.5, 60.0, 9.5)) < 1e-6, "{still}");
    let up_west = MoveIntent {
        heading: DVec2::NEG_X,
        rise: 1.0,
        ..EAST
    };
    want(&mut w, fish, up_west);
    wait(&mut w, 60);
    let top = body(&w, fish).aabb().max.y;
    assert!(body(&w, fish).position.x < 4.0);
    assert!((63.0..64.1).contains(&top), "it stays in the water: {top}");
    want(&mut w, fish, MoveIntent { rise: -0.5, ..EAST });
    wait(&mut w, 30);
    assert!(body(&w, fish).position.y < 62.0);
    // To the bank, and out.
    want(
        &mut w,
        cow,
        MoveIntent {
            heading: DVec2::NEG_X,
            ..EAST
        },
    );
    wait(&mut w, 100);
    assert!(body(&w, cow).position.y >= 64.0 && body(&w, cow).position.x < 0.0);
}

/// Of any size, the body in the water and the eyes out: it never drowns.
#[test]
fn a_swimmer_is_mostly_under_water_and_breathes() {
    let mut w = field();
    pool(&mut w);
    // What is above the water in the end, blocks being full up to 7/8 there.
    const SURFACE: f64 = 63.875;
    for scale in [1.0, 0.5, 0.25] {
        let cow = spawn(&mut w, "strata:cow", [3.5, 59.0, 6.5]);
        w.game.resize_mob(cow, scale);
        wait(&mut w, 200);
        for heading in [DVec2::ZERO, DVec2::X] {
            want(&mut w, cow, MoveIntent { heading, ..EAST });
            wait(&mut w, 20);
            for _ in 0..40 {
                wait(&mut w, 1);
                let body = body(&w, cow);
                let under = (SURFACE - body.position.y) / body.stature.height;
                assert!((0.7..0.85).contains(&under), "{scale}: {under}");
                assert!(body.eyes().y > SURFACE);
            }
        }
        wait(&mut w, 400);
        assert_eq!(w.game.ecs.healths.get(cow).unwrap().current, 10.0);
        assert_eq!(state(&w, cow).breathless, 0);
        w.game.ecs.despawn(cow);
    }
}

#[test]
fn a_current_carries_it_away() {
    let mut w = field();
    for level in 1..=7 {
        let name = format!("strata:water__{level}");
        fill(&mut w, [level, 63, 3], [level, 63, 5], &name);
    }
    let cow = spawn(&mut w, "strata:cow", [2.0, 63.0, 4.5]);
    wait(&mut w, 60);
    let x = body(&w, cow).position.x;
    assert!(x > 3.0, "{x}");
}

#[test]
fn a_flyer_takes_off_hovers_lands_and_leaves_the_water() {
    let mut w = field();
    let bat = spawn(&mut w, "test:bat", [8.5, 64.0, 8.5]);
    wait(&mut w, 5);
    assert!(!body(&w, bat).flying);
    let up = MoveIntent {
        rise: 1.0,
        ..MoveIntent::default()
    };
    want(&mut w, bat, up);
    wait(&mut w, 20);
    let height = body(&w, bat).position.y;
    assert!(body(&w, bat).flying && height > 67.0, "{height}");
    assert_eq!(state(&w, bat).posture, Posture::Airborne);
    want(&mut w, bat, EAST);
    wait(&mut w, 10);
    let level = body(&w, bat).position;
    wait(&mut w, 10);
    let on = body(&w, bat).position;
    assert!((on.y - level.y).abs() < 0.01 && on.x > level.x + 2.0);
    let down = MoveIntent {
        rise: -1.0,
        ..MoveIntent::default()
    };
    want(&mut w, bat, down);
    wait(&mut w, 60);
    assert!(!body(&w, bat).flying && body(&w, bat).on_ground);
    assert_eq!(w.game.ecs.healths.get(bat).unwrap().current, 10.0);

    pool(&mut w);
    let soaked = spawn(&mut w, "test:bat", [3.5, 60.0, 3.5]);
    wait(&mut w, 40);
    assert!(body(&w, soaked).position.y > 63.5, "out of the water");
}

#[test]
fn a_block_on_it_pushes_it_out_and_unloaded_ground_holds_it() {
    let mut w = field();
    let cow = spawn(&mut w, "strata:cow", [8.8, 64.0, 8.5]);
    wait(&mut w, 2);
    fill(&mut w, [8, 64, 8], [8, 65, 8], "strata:stone");
    wait(&mut w, 1);
    let space = body(&w, cow).aabb();
    assert!(space.min.x >= 9.0, "{space:?}");
    wait(&mut w, 40);
    assert_eq!(w.game.ecs.healths.get(cow).unwrap().current, 10.0);

    // The last loaded column ends at x = 32.
    want(&mut w, cow, MoveIntent { run: true, ..EAST });
    wait(&mut w, 200);
    let at = body(&w, cow).position;
    assert!((29.0..32.0).contains(&at.x) && at.y == 64.0, "{at}");
    assert!(!state(&w, cow).awake, "it waits for the next column");
}

#[test]
fn a_crowd_parts_without_anyone_leaving_through_a_wall() {
    let mut w = field();
    fill(&mut w, [4, 64, 4], [10, 66, 10], "strata:stone");
    fill(&mut w, [5, 64, 5], [9, 66, 9], "strata:air");
    let herd: Vec<Entity> = (0..12)
        .map(|_| spawn(&mut w, "strata:cow", [7.5, 64.0, 7.5]))
        .collect();
    wait(&mut w, 200);
    let boxes: Vec<_> = herd.iter().map(|&cow| body(&w, cow).aabb()).collect();
    for space in &boxes {
        assert!(space.min.x >= 5.0 - 1e-6 && space.max.x <= 10.0 + 1e-6);
        assert!(space.min.z >= 5.0 - 1e-6 && space.max.z <= 10.0 + 1e-6);
    }
    let middle = |i: usize| (boxes[i].min + boxes[i].max) / 2.0;
    let pairs = (0..12).flat_map(|a| (0..a).map(move |b| (a, b)));
    let closest = pairs.map(|(a, b)| middle(a).distance(middle(b)));
    let closest = closest.fold(f64::MAX, f64::min);
    assert!(closest > 0.5, "spread out: {closest}");
}

#[test]
fn it_steps_aside_for_the_player_and_moves_them_a_little() {
    let mut w = field();
    w.game.set_mode(strata_protocol::GameMode::Survival);
    super::vitals_tests::place_body(&mut w, DVec3::new(8.5, 64.0, 8.5));
    let cow = spawn(&mut w, "strata:cow", [8.8, 64.0, 8.5]);
    wait(&mut w, 60);
    let player = w.game.player_body().unwrap().position;
    let shoved = body(&w, cow).position.x - 8.8;
    let moved = 8.5 - player.x;
    assert!(shoved > 0.05 && moved > 0.0, "{shoved} {moved}");
    assert!(
        !w.game
            .player_body()
            .unwrap()
            .aabb()
            .overlaps(&body(&w, cow).aabb())
    );
}

#[test]
fn the_same_world_moves_the_same_way_twice() {
    let run = || {
        let mut w = field();
        fill(&mut w, [6, 64, 2], [6, 64, 12], "strata:stone");
        let mobs: Vec<Entity> = (0..20)
            .map(|i| {
                let name = ["strata:cow", "strata:zombie", "test:bat"][i % 3];
                let mob = spawn(&mut w, name, [3.0 + 0.1 * i as f64, 64.0, 7.0]);
                let angle = i as f64;
                let intent = MoveIntent {
                    heading: DVec2::new(angle.cos(), angle.sin()),
                    rise: 0.2,
                    ..EAST
                };
                want(&mut w, mob, intent);
                mob
            })
            .collect();
        wait(&mut w, 100);
        mobs.iter().map(|&mob| body(&w, mob)).collect::<Vec<_>>()
    };
    assert_eq!(run(), run());
}

#[test]
fn a_mind_gone_wrong_moves_nothing() {
    let mut w = field();
    let cow = spawn(&mut w, "strata:cow", [8.5, 64.0, 8.5]);
    for heading in [DVec2::NAN, DVec2::X * f64::INFINITY] {
        want(&mut w, cow, MoveIntent { heading, ..EAST });
        wait(&mut w, 3);
        assert_eq!(body(&w, cow).position, DVec3::new(8.5, 64.0, 8.5));
    }
    want(
        &mut w,
        cow,
        MoveIntent {
            heading: DVec2::X * 50.0,
            ..EAST
        },
    );
    wait(&mut w, 20);
    assert!(
        body(&w, cow).position.x < 10.2,
        "never faster than its species"
    );
}
