//! Where monsters come around what someone built: inside its dark rooms, not around them.

#![allow(clippy::unwrap_used)]

use super::spawn_roof_tests::stay;
use super::spawn_tests::{land, layer, places};
use super::tests::{World, block, wait};
use super::*;
use strata_core::content::Content;
use strata_core::spawning::Wild;

/// A building of 20 blocks, on the ground at 64, and as far on the other side.
const LOW: DVec3 = DVec3::new(40.0, 64.0, 0.0);
const HIGH: DVec3 = DVec3::new(60.0, 69.0, 20.0);
const MIRROR: DVec3 = DVec3::new(-83.0, 0.0, 0.0);

fn monsters(content: &mut Content, change: impl Fn(&mut Wild)) {
    for (_, category) in &mut content.spawning.categories {
        category.apart = None;
        if let Some(wild) = &mut category.wild {
            change(wild);
        }
    }
}

fn fill(w: &mut World, name: &str, (low, high): (DVec3, DVec3)) {
    let block = block(&w.content, name);
    let (low, high) = (low.as_ivec3(), high.as_ivec3());
    for x in low.x..high.x {
        for y in low.y..high.y {
            for z in low.z..high.z {
                w.loader.set_block(BlockPos::new(x, y, z), block);
            }
        }
    }
}

fn building(w: &mut World) {
    fill(w, "strata:oak_planks", (LOW, HIGH));
    fill(w, "strata:air", (LOW + 1.0, HIGH - 1.0));
}

/// Where each came, at once taken away.
fn came(w: &mut World, ticks: u32) -> Vec<DVec3> {
    let mut all = Vec::new();
    for _ in 0..ticks {
        wait(w, 1);
        all.extend(places(w, "strata:zombie"));
        let mobs: Vec<Entity> = w.game.ecs.mobs.iter().map(|(entity, _)| entity).collect();
        for mob in mobs {
            w.game.remove_mob(mob);
        }
    }
    all
}

fn between(places: &[DVec3], low: DVec3, high: DVec3) -> usize {
    let inside = |at: &&DVec3| at.cmpge(low).all() && at.cmplt(high).all();
    places.iter().filter(inside).count()
}

/// In the building, and on it, around and under; then the same on the other side, where
/// nothing is.
fn counted(places: &[DVec3]) -> (usize, usize, usize) {
    let inside = between(places, LOW + 1.0, HIGH - 1.0);
    let margin = DVec3::new(8.0, 16.0, 8.0);
    let (low, high) = (LOW - margin, HIGH + margin);
    let all = between(places, low, high);
    (
        inside,
        all - inside,
        between(places, low + MIRROR, high + MIRROR),
    )
}

#[test]
fn at_night_groups_look_in_a_building_and_neither_on_it_nor_around() {
    let mut w = land(|content| monsters(content, |wild| wild.built = 1.0));
    layer(&mut w, 55, "strata:stone");
    building(&mut w);
    let (inside, around, elsewhere) = counted(&came(&mut w, 1500));
    assert!(inside > 200, "{inside} inside");
    assert!(
        2 * around < 3 * elsewhere,
        "{around} around, {elsewhere} where nothing is"
    );
}

#[test]
fn a_low_wall_or_a_bridge_brings_nobody() {
    for height in [64.0, 67.0] {
        let mut w = land(|content| monsters(content, |wild| wild.built = 1.0));
        layer(&mut w, 55, "strata:stone");
        let low = LOW.with_y(height);
        fill(
            &mut w,
            "strata:oak_planks",
            (low, low + DVec3::new(20.0, 1.0, 3.0)),
        );
        let (inside, around, elsewhere) = counted(&came(&mut w, 1500));
        let all = inside + around;
        assert!(
            2 * all < 3 * elsewhere,
            "{all} there, {elsewhere} where nothing is"
        );
    }
}

#[test]
fn where_the_wild_is_like_the_rest_buildings_bring_nobody_more() {
    let run = |built| {
        let mut w = land(|content| monsters(content, |wild| wild.built = built));
        w.game.set_wild_danger(0);
        building(&mut w);
        came(&mut w, 600)
    };
    let without = run(0.0);
    assert!(!without.is_empty());
    assert!(run(1.0) == without);
}

#[test]
fn a_furnished_house_does_not_keep_them_from_the_rest_of_the_land() {
    let run = |built| {
        let mut w = land(|content| {
            monsters(content, |wild| (wild.near, wild.built) = (0.0, built));
        });
        building(&mut w);
        fill(
            &mut w,
            "strata:chest",
            (LOW + 1.0, LOW + DVec3::new(19.0, 2.0, 4.0)),
        );
        came(&mut w, 1500).len()
    };
    let (with, without) = (run(1.0), run(0.0));
    assert!(10 * with > 9 * without, "{with} instead of {without}");
}

#[test]
fn groups_of_two_fill_the_caves_by_day() {
    let mut w = land(|content| {
        stay(content);
        for rule in &mut content.spawning.rules {
            rule.def.group = (2, 2);
        }
    });
    layer(&mut w, 55, "strata:stone");
    w.game.daylight = 1.0;
    // The side of the player is known before the first group.
    w.game.set_creature_spawning(false);
    wait(&mut w, 40);
    w.game.set_creature_spawning(true);
    wait(&mut w, 1200);
    let there = places(&w, "strata:zombie").len();
    assert_eq!(there, 24);
}

#[test]
fn those_who_give_way_are_not_always_the_farthest() {
    let mut w = land(stay);
    layer(&mut w, 55, "strata:stone");
    w.game.daylight = 1.0;
    wait(&mut w, 6000);
    let player = w.game.player_body().unwrap().position;
    let all = places(&w, "strata:zombie");
    let away = all.iter().map(|at| at.distance(player)).sum::<f64>() / all.len() as f64;
    assert!(away > 40.0, "{away} blocks on average");
}
