//! New land getting its creatures, once, the same for the same seed.

#![allow(clippy::unwrap_used)]

use super::mob_tests::body;
use super::spawn_tests::{SEED, land, layer, places};
use super::tests::{World, wait};
use super::*;
use strata_core::content::Content;
use strata_core::dimension::DimensionId;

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
