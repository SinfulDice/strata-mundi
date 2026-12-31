//! Monsters on both sides of a roof: the caves and the surface, and a dark room built to
//! bring them.

#![allow(clippy::unwrap_used)]

use super::mob_tests::body;
use super::spawn_tests::{land, layer, places};
use super::tests::{World, block, wait, world_with};
use super::*;
use std::collections::BTreeSet;
use strata_core::content::Content;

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
    assert_eq!(under, LIMIT, "the surface has no place for them");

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

fn zombies(w: &World) -> BTreeSet<Entity> {
    let mobs = w.game.ecs.mobs.iter();
    mobs.map(|(entity, _)| entity).collect()
}

fn outside(w: &World) -> BTreeSet<Entity> {
    let above = |&mob: &Entity| body(w, mob).position.y > 62.0;
    zombies(w).into_iter().filter(above).collect()
}

/// Nobody goes away for being far; only for leaving their place to another.
pub(super) fn stay(content: &mut Content) {
    for (_, category) in &mut content.spawning.categories {
        if let Some(vanishes) = &mut category.vanishes {
            (vanishes.from, vanishes.beyond) = (200.0, 200.0);
        }
    }
}

#[test]
fn walking_through_a_tunnel_sends_nobody_away() {
    let mut w = land(stay);
    layer(&mut w, 55, "strata:stone");
    wait(&mut w, 600);
    let before = outside(&w);
    assert!(before.len() >= LIMIT - 9);
    let (up, under) = (DVec3::new(8.5, 64.0, 8.5), DVec3::new(8.5, 56.0, 8.5));
    for _ in 0..6 {
        super::vitals_tests::place_body(&mut w, under);
        wait(&mut w, 20 * 25);
        super::vitals_tests::place_body(&mut w, up);
        wait(&mut w, 20 * 25);
    }
    assert_eq!(outside(&w), before);
    // Who stays below ends up with company there.
    super::vitals_tests::place_body(&mut w, under);
    wait(&mut w, 20 * 60);
    assert!(outside(&w).len() < before.len());
    assert_eq!(zombies(&w).len(), LIMIT);
}

#[test]
fn caves_keep_everyone_until_the_surface_has_a_place() {
    let mut w = land(stay);
    layer(&mut w, 55, "strata:stone");
    w.game.daylight = 1.0;
    wait(&mut w, 1200);
    for _ in 0..20 {
        assert_eq!(sides(&w), (0, LIMIT), "the surface has no place by day");
        wait(&mut w, 100);
    }
    // Night comes: they give way as others come.
    w.game.daylight = 0.0;
    wait(&mut w, MINUTE);
    let (above, under) = sides(&w);
    assert_eq!(under, 9, "{above} above");
}

#[test]
fn a_group_never_takes_more_than_the_share_across_the_roof() {
    let mut w = hollow();
    for _ in 0..600 {
        wait(&mut w, 1);
        let (_, under) = sides(&w);
        assert!(under <= 9, "{under}");
    }
}

/// A room of planks 20 blocks wide, 40 blocks east of the player.
struct Farm {
    floors: i32,
    inside: &'static str,
    /// A dark hall under the land.
    caves: bool,
    /// The player looks at it, and at the grass on its way.
    watched: bool,
}

const FARM: Farm = Farm {
    floors: 1,
    inside: "strata:air",
    caves: false,
    watched: false,
};

/// Monsters a minute in the room, by day, and the shortest time between two groups, in
/// ticks. They are taken away as they come, as a farm does.
fn farmed(farm: &Farm) -> (f32, u64) {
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
    if farm.caves {
        layer(&mut w, 55, "strata:stone");
    }
    if farm.watched {
        w.game.set_look([std::f32::consts::FRAC_PI_2, 0.0]);
    }
    w.game.daylight = 1.0;
    let (planks, inside) = (
        block(&w.content, "strata:oak_planks"),
        block(&w.content, farm.inside),
    );
    let (low, high, top) = (38, 59, 64 + 4 * farm.floors);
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
    let (mut caught, mut last, mut shortest) = (0, None, u64::MAX);
    let mut known = 0;
    for _ in 0..MINUTES * MINUTE {
        wait(&mut w, 1);
        let there = zombies(&w);
        if there.len() > known {
            let tick = w.game.tick;
            shortest = shortest.min(last.map_or(u64::MAX, |last| tick - last));
            last = Some(tick);
        }
        if w.game.tick.is_multiple_of(200) {
            for mob in there {
                if body(&w, mob).position.y > 62.0 {
                    caught += 1;
                    w.game.remove_mob(mob);
                }
            }
        }
        known = zombies(&w).len();
    }
    (caught as f32 / MINUTES as f32, shortest)
}

#[test]
fn a_dark_room_built_far_from_home_brings_monsters() {
    let (rate, shortest) = farmed(&FARM);
    assert!(rate >= 2.0, "{rate} a minute");
    assert!(shortest >= 160, "{shortest} ticks between two groups");
    let lit = Farm {
        inside: "strata:torch",
        ..FARM
    };
    assert_eq!(farmed(&lit).0, 0.0);
}

#[test]
fn a_dark_room_brings_monsters_in_sight_of_the_player_and_above_caves() {
    let watched = farmed(&Farm {
        watched: true,
        ..FARM
    });
    assert!(watched.0 >= 2.0, "{} a minute", watched.0);
    let above_caves = farmed(&Farm {
        caves: true,
        ..FARM
    });
    assert!(above_caves.0 >= 0.5, "{} a minute", above_caves.0);
}

#[test]
fn those_of_the_caves_stay_out_of_the_night_and_of_buildings() {
    let night = |floor: &str| {
        let mut w = land(|content| {
            for rule in &mut content.spawning.rules {
                rule.def.caves = true;
            }
        });
        layer(&mut w, 55, floor);
        w.game.daylight = 0.0;
        wait(&mut w, 600);
        sides(&w)
    };
    let (above, under) = night("strata:stone");
    assert!(above == 0 && under > 0, "{above} and {under}");
    assert_eq!(
        night("strata:cobblestone"),
        (0, 0),
        "someone laid that floor"
    );
}
