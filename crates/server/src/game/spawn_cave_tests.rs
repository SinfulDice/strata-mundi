//! Those who only live in natural caves: where they come, and that they take no turn from the
//! others where there is no cave.

#![allow(clippy::unwrap_used)]

use super::spawn_tests::{land, layer, places, rule_of};
use super::tests::{World, block, wait};
use super::*;
use strata_core::spawning::SpawnRule;

/// The top of the ground is at 64; a hall with this floor under it, and so many blocks of
/// stone over the hall.
fn hall(w: &mut World, floor: &str, thickness: i32) {
    layer(w, 55, floor);
    (0..thickness - 1).for_each(|up| layer(w, 62 - up, "strata:stone"));
}

/// How many zombies, who only live in caves here, come in half a minute by night.
fn in_caves(build: impl FnOnce(&mut World)) -> Vec<DVec3> {
    let mut w = land(|content| rule_of(content, "strata:zombie").def.caves = true);
    build(&mut w);
    wait(&mut w, 600);
    places(&w, "strata:zombie")
}

#[test]
fn those_of_the_caves_stay_out_of_the_night_and_of_buildings() {
    let all = in_caves(|w| hall(w, "strata:stone", 6));
    assert!(
        !all.is_empty() && all.iter().all(|at| at.y < 62.0),
        "{all:?}"
    );
    let laid = in_caves(|w| hall(w, "strata:cobblestone", 6));
    assert!(laid.is_empty(), "someone laid that floor: {laid:?}");
}

#[test]
fn a_roof_of_logs_over_bare_earth_is_no_cave() {
    let all = in_caves(|w| layer(w, 68, "strata:oak_log"));
    assert!(all.is_empty(), "{all:?}");
}

#[test]
fn under_an_arch_is_no_cave() {
    let all = in_caves(|w| {
        let stone = block(&w.content, "strata:stone");
        for (x, z) in (30..36).flat_map(|x| (-60..60).map(move |z| (x, z))) {
            for y in 68..76 {
                w.loader.set_block(BlockPos::new(x, y, z), stone);
            }
        }
    });
    assert!(all.is_empty(), "{all:?}");
}

#[test]
fn where_there_is_no_cave_they_take_no_turn_from_the_others() {
    let came = |weight| {
        let mut w = land(|content| {
            let zombie = rule_of(content, "strata:zombie").clone();
            let cow = rule_of(content, "strata:cow");
            let kind = cow.kind;
            *cow = SpawnRule { kind, ..zombie };
            (cow.def.weight, cow.def.caves) = (weight, true);
        });
        let mut count = 0;
        for _ in 0..1500 {
            wait(&mut w, 1);
            let mobs: Vec<Entity> = w.game.ecs.mobs.iter().map(|(entity, _)| entity).collect();
            count += mobs.len();
            mobs.into_iter().for_each(|mob| w.game.remove_mob(mob));
        }
        count
    };
    let (with, without) = (came(1000), came(0));
    assert!(without > 300, "{without}");
    assert!(10 * with > 9 * without, "{with} instead of {without}");
}

#[test]
fn out_of_its_cave_and_out_of_sight_it_goes_away() {
    let left = |y: f64| {
        let mut w = land(|content| rule_of(content, "strata:zombie").def.caves = true);
        hall(&mut w, "strata:stone", 6);
        w.game.set_creature_spawning(false);
        for x in 0..10 {
            let at = [30.5 + f64::from(x), y, 0.5];
            super::mob_tests::spawn(&mut w, "strata:zombie", at);
        }
        // The night is dark enough for it everywhere.
        wait(&mut w, 1800);
        places(&w, "strata:zombie").len()
    };
    assert_eq!(left(56.0), 10, "at home");
    assert!(left(64.0) < 5);
}
