//! New land getting its creatures, once, the same for the same seed.

#![allow(clippy::unwrap_used)]

use super::mob_tests::body;
use super::spawn_tests::{REACH, SEED, flat, land, layer, places, square};
use super::tests::{World, block, wait};
use super::*;
use strata_core::content::Content;
use strata_core::coords::ColumnPos;
use strata_core::dimension::DimensionId;
use strata_core::spawning::Hours;

/// New land where each column has its herd.
fn new_land(seed: u64, edit: impl FnOnce(&mut Content)) -> World {
    let mut w = land(|content| {
        let all = content.spawning.categories.iter_mut();
        all.filter(|(_, category)| !category.monsters)
            .for_each(|(_, category)| category.settles = 0.1);
        edit(content);
    });
    let terra = DimensionId("strata:terra".parse().unwrap());
    w.game.set_world_seed(seed, &terra);
    w
}

#[test]
fn new_land_gets_herds_that_hold_together_even_at_night() {
    let mut w = new_land(SEED, |content| {
        for (_, category) in &mut content.spawning.categories {
            category.every = 0.0;
        }
    });
    let mut herds = 0;
    let mut known: Vec<Entity> = Vec::new();
    for _ in 0..100 {
        wait(&mut w, 1);
        let new: Vec<Entity> = (w.game.ecs.mobs.iter())
            .map(|(entity, _)| entity)
            .filter(|entity| !known.contains(entity))
            .collect();
        known.extend(&new);
        let at: Vec<DVec3> = new.iter().map(|&mob| body(&w, mob).position).collect();
        for a in &at {
            // Several herds may come in the same tick: each cow has two others near.
            let near = at.iter().filter(|b| a.distance(**b) < 24.0).count();
            assert!(near >= 3, "a cow alone at {a}");
            assert!(a.distance(DVec3::new(8.5, 64.0, 8.5)) >= 24.0);
        }
        herds += usize::from(!new.is_empty());
    }
    let cows = places(&w, "strata:cow").len();
    assert!(herds > 1 && (20..=50).contains(&cows), "{herds} {cows}");
    wait(&mut w, 400);
    assert_eq!(places(&w, "strata:cow").len(), cows, "once and for all");
    let boxes: Vec<_> = known.iter().map(|&mob| body(&w, mob).aabb()).collect();
    let overlap = |i: usize| boxes[..i].iter().any(|other| other.overlaps(&boxes[i]));
    assert!(!(0..boxes.len()).any(overlap), "nobody inside another");
}

#[test]
fn land_someone_changed_and_a_world_without_creatures_stay_empty() {
    let mut w = new_land(SEED, |_| {});
    layer(&mut w, 62, "strata:stone");
    wait(&mut w, 100);
    assert!(places(&w, "strata:cow").is_empty());

    let mut w = new_land(SEED, |_| {});
    w.game.set_creature_spawning(false);
    wait(&mut w, 150);
    assert!(places(&w, "strata:cow").is_empty());
    // Allowed later, they come: the land was not marked.
    w.game.set_creature_spawning(true);
    wait(&mut w, 150);
    assert!(places(&w, "strata:cow").len() > 10);
}

#[test]
fn the_same_seed_brings_the_same_creatures() {
    let run = |seed| {
        let mut w = new_land(seed, |_| {});
        wait(&mut w, 150);
        let all = w.game.ecs.mobs.iter();
        all.map(|(mob, state)| (state.kind, state.yaw.to_bits(), body(&w, mob).position))
            .collect::<Vec<_>>()
    };
    let first = run(SEED);
    assert!(first.len() > 30);
    assert_eq!(first, run(SEED));
    assert_ne!(first, run(SEED + 1));
}

#[test]
fn land_built_on_while_it_waited_stays_empty() {
    let mut w = new_land(SEED, |_| {});
    w.game.set_creature_spawning(false);
    wait(&mut w, 20);
    layer(&mut w, 62, "strata:stone");
    w.game.set_creature_spawning(true);
    wait(&mut w, 150);
    assert!(places(&w, "strata:cow").is_empty());
}

/// Nobody is short of room, and herds of eight are whole or not at all.
fn herds_of_eight(content: &mut Content) {
    for (_, category) in &mut content.spawning.categories {
        category.limit = 1000;
    }
    let mut rules = content.spawning.rules.iter_mut();
    let cow = rules.find(|rule| rule.def.hours == Hours::Day).unwrap();
    (cow.def.group, cow.def.spread) = ((8, 8), 11);
}

#[test]
fn land_the_player_looks_at_waits_and_gets_the_same_herds() {
    // Turning on the spot, herds half in sight are met at every angle.
    let settled = |seed, looks: &dyn Fn(f32) -> [f32; 2]| {
        // Few enough not to be in the way of each other, whoever comes first.
        let mut w = new_land(seed, |content| {
            herds_of_eight(content);
            for (_, category) in &mut content.spawning.categories {
                category.settles /= 6.0;
            }
        });
        w.game.set_creature_spawning(false);
        wait(&mut w, 120);
        w.game.set_creature_spawning(true);
        for step in 0..72 {
            w.game.set_look(looks(step as f32 * 0.0873));
            wait(&mut w, 20);
        }
        let before = places(&w, "strata:cow").len();
        w.game.set_look([0.0, 1.5]);
        wait(&mut w, 100);
        let mut all: Vec<_> = (places(&w, "strata:cow").iter())
            .map(|at| at.floor().as_ivec3().to_array())
            .collect();
        all.sort_unstable();
        (before, all)
    };
    let mut waited = 0;
    for seed in 3..6 {
        let (_, unseen) = settled(seed, &|_| [0.0, 1.5]);
        let (_, after) = settled(seed, &|turn| [turn, 0.0]);
        assert_eq!(after, unseen);
        let (before, after) = settled(seed, &|_| [0.0, 0.0]);
        waited += after.len() - before;
        assert_eq!(after, unseen);
    }
    assert!(waited > 0);
}

#[test]
fn land_where_a_herd_never_fits_is_done_with_and_keeps_nobody_away() {
    let mut w = new_land(SEED, |content| {
        herds_of_eight(content);
        for (_, category) in &mut content.spawning.categories {
            category.settles = f32::from(u8::from(!category.monsters));
        }
    });
    // Grass in rows too far apart for all the eight.
    let stone = block(&w.content, "strata:stone");
    let grass = block(&w.content, "strata:grass_block");
    for pos in square(REACH) {
        let mut column = flat(pos, stone);
        for x in 0..16 {
            for z in [0, 4, 8, 12] {
                column.set(x, 63, z, grass);
            }
        }
        w.loader.insert(column);
    }
    wait(&mut w, 400);
    // At the edge, the land beside is not there yet.
    let edge = |pos: &ColumnPos| pos.x.abs().max(pos.z.abs()) == REACH;
    assert!(w.game.population.waiting().iter().all(edge));
    assert!(places(&w, "strata:zombie").len() > 20);
}

#[test]
fn land_waits_once_however_often_it_comes() {
    let mut w = new_land(SEED, |_| {});
    w.game.set_creature_spawning(false);
    let grass = block(&w.content, "strata:grass_block");
    for _ in 0..5 {
        for pos in square(REACH) {
            w.loader.insert(flat(pos, grass));
        }
        wait(&mut w, 1);
    }
    let columns = square(REACH).count();
    assert!(w.game.population.waiting().len() <= columns);
    w.loader.update(&crate::loader::Viewer {
        x: 8000.0,
        z: 0.0,
        yaw: 0.0,
        view_distance: 2,
    });
    wait(&mut w, 20);
    assert_eq!(w.game.population.waiting(), [], "gone, it no longer waits");
}
