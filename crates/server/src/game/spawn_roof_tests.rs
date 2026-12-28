//! Monsters on both sides of a roof: the caves and the surface, and a dark room built to
//! bring them.

#![allow(clippy::unwrap_used)]

use super::spawn_tests::{land, layer, places};
use super::tests::{World, block, wait, world_with};
use super::*;

const LIMIT: usize = 24;
const MINUTE: u32 = 1200;

/// Zombies above and under the ground, whose top is at 64.
fn sides(w: &World) -> (usize, usize) {
    let all = places(w, "strata:zombie");
    let under = all.iter().filter(|at| at.y < 62.0).count();
    (all.len() - under, under)
}

/// A dark hall under the whole land, by day as by night.
fn hollow() -> World {
    let mut w = land(|_| {});
    layer(&mut w, 55, "strata:stone");
    w
}

#[test]
fn caves_leave_room_to_the_surface_and_empty_themselves_for_it() {
    let mut w = hollow();
    w.game.daylight = 1.0;
    wait(&mut w, 600);
    let (above, under) = sides(&w);
    assert_eq!(above, 0, "by day");
    assert!((9..=11).contains(&under), "{under} under a player outside");

    w.game.daylight = 0.0;
    wait(&mut w, 600);
    let (above, under) = sides(&w);
    assert!(above >= LIMIT - 12 && under <= 12, "{above} and {under}");

    // The player goes down: the caves are theirs, and the surface empties in turn.
    super::vitals_tests::place_body(&mut w, DVec3::new(8.5, 56.0, 8.5));
    wait(&mut w, 4 * MINUTE);
    let (above, under) = sides(&w);
    assert!(above <= 12 && under >= LIMIT - 12, "{above} and {under}");
}

#[test]
fn without_apart_the_caves_take_everything() {
    let mut w = land(|content| {
        for (_, category) in &mut content.spawning.categories {
            category.apart = None;
        }
    });
    layer(&mut w, 55, "strata:stone");
    w.game.daylight = 1.0;
    wait(&mut w, 600);
    w.game.daylight = 0.0;
    wait(&mut w, 600);
    let (above, under) = sides(&w);
    assert!(above * 4 < under, "{above} and {under}");
}

/// Monsters a minute in dark rooms of planks 20 blocks wide, one over the other, 40 blocks
/// from the player. They are taken away as they come, as a farm does.
fn farmed(floors: i32, inside: &str) -> f32 {
    const MINUTES: u32 = 30;
    let every = {
        let categories = world_with(|_| {}).content.spawning.categories.clone();
        let monsters = categories.iter().find(|(_, category)| category.monsters);
        monsters.unwrap().1.every
    };
    let mut w = land(|content| {
        for (_, category) in &mut content.spawning.categories {
            category.every = if category.monsters { every } else { 0.0 };
        }
    });
    w.game.daylight = 1.0;
    let (planks, inside) = (
        block(&w.content, "strata:oak_planks"),
        block(&w.content, inside),
    );
    let (low, high, top) = (38, 59, 64 + 4 * floors);
    for (x, y, z) in (low..=high)
        .flat_map(|x| (64..=top).map(move |y| (x, y)))
        .flat_map(|(x, y)| (0..=high - low).map(move |z| (x, y, z - 2)))
    {
        let wall = x == low || x == high || z == -2 || z == high - low - 2;
        if wall || (y - 64) % 4 == 0 {
            w.loader.set_block(BlockPos::new(x, y, z), planks);
        } else if (y - 64) % 4 == 1 && (x - low) % 5 == 2 && (z + 2) % 5 == 2 {
            w.loader.set_block(BlockPos::new(x, y, z), inside);
        }
    }
    let mut caught = 0;
    for _ in 0..MINUTES * 6 {
        wait(&mut w, MINUTE / 6);
        let all: Vec<_> = w.game.ecs.mobs.iter().map(|(entity, _)| entity).collect();
        caught += all.len();
        all.into_iter().for_each(|mob| w.game.remove_mob(mob));
    }
    caught as f32 / MINUTES as f32
}

#[test]
fn a_dark_room_built_far_from_home_brings_monsters() {
    let (one, three) = (farmed(1, "strata:air"), farmed(3, "strata:air"));
    println!("one floor: {one} a minute; three: {three}");
    assert!(one >= 0.5, "{one} a minute");
    assert!(three >= 1.5, "{three} a minute");
    assert_eq!(farmed(1, "strata:torch"), 0.0, "lit");
}
