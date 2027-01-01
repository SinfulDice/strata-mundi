//! Blocks that leave room in their cell: hitting them inside it, standing against walls,
//! getting up beside them, burning on them.

#![allow(clippy::unwrap_used)]

use super::family_tests::{lay, name_at};
use super::storage_tests::survival;
use super::tests::{World, block, place, world};
use super::vitals_tests::put_block;
use super::*;
use strata_core::content::Face;
use strata_core::raycast::RayHit;

const CELL: BlockPos = BlockPos { x: 8, y: 64, z: 6 };

/// `name` at `CELL`, two blocks north of the player, whole stone all around but to the
/// south.
fn walled_in(name: &str) -> World {
    let mut w = survival();
    for face in Face::ALL {
        if face != Face::South {
            put_block(&mut w, CELL.neighbour(face), "strata:stone");
        }
    }
    put_block(&mut w, CELL, name);
    w
}

fn starts(w: &mut World, face: Face) -> bool {
    w.game.start_break(&w.loader, CELL, face);
    let mining = w.game.ecs.controls.get(w.game.player).unwrap().mining;
    w.game.stop_break();
    mining.is_some()
}

#[test]
fn faces_inside_the_cell_are_hit_whatever_is_in_front() {
    for (name, face) in [
        ("strata:stone_slab", Face::Up),
        ("strata:oak_stairs", Face::Up),
        ("strata:oak_stairs", Face::South),
        ("strata:oak_trapdoor", Face::Up),
        ("strata:oak_chair", Face::Up),
        ("strata:oak_shelf", Face::Up),
        ("strata:oak_door", Face::South),
        ("strata:oak_table", Face::South),
    ] {
        assert!(starts(&mut walled_in(name), face), "{name} {face:?}");
    }
}

#[test]
fn covered_faces_and_faces_turned_away_are_not_hit() {
    assert!(!starts(&mut walled_in("strata:stone"), Face::Up));
    assert!(!starts(&mut walled_in("strata:oak_table"), Face::Up));
    assert!(!starts(&mut walled_in("strata:stone_slab__top"), Face::Up));
    assert!(!starts(&mut walled_in("strata:stone_slab"), Face::North));
}

#[test]
fn a_wall_is_not_laid_under_feet_it_would_hold() {
    for name in ["strata:cobblestone_wall", "strata:oak_fence"] {
        let mut w = world();
        let under = RayHit::middle(BlockPos::new(8, 63, 8), Face::Up);
        let raise = |w: &mut World, y: f64| {
            let body = w.game.ecs.bodies.get_mut(w.game.player).unwrap();
            body.position.y = y;
            body.flying = true;
        };
        raise(&mut w, 65.2);
        assert!(lay(&mut w, under, name).is_empty(), "{name}: feet in it");
        raise(&mut w, 65.6);
        assert!(!lay(&mut w, under, name).is_empty(), "{name}: above it");
    }
}

#[test]
fn what_a_wall_lifts_stands_on_its_barrier() {
    let mut w = world();
    put_block(&mut w, BlockPos::new(8, 64, 8), "strata:cobblestone_wall");
    let top = w.game.free_above(&w.loader, BlockPos::new(8, 64, 8));
    assert!((top - 65.5).abs() < 1e-9, "{top}");
}

#[test]
fn nobody_gets_up_on_a_wall_beside_the_bed() {
    let foot = BlockPos::new(8, 64, 4);
    let ground = |w: &mut World, name: &str| {
        for (x, z) in (6..=10).flat_map(|x| (1..=6).map(move |z| (x, z))) {
            put_block(w, BlockPos::new(x, 63, z), name);
        }
    };
    let mut w = survival();
    ground(&mut w, "strata:stone");
    let bed = block(&w.content, "strata:red_bed");
    assert!(!place(&mut w, BlockPos::new(8, 63, 4), Face::Up, bed).is_empty());
    let beside = w.game.room_around_bed(&w.loader, foot).unwrap();
    assert_eq!(beside.y, 64);
    let beds = [
        w.loader.block(foot),
        w.loader.block(foot.neighbour(Face::North)),
    ];
    for name in [
        "strata:cobblestone_wall",
        "strata:oak_fence",
        "strata:stone_slab",
    ] {
        ground(&mut w, name);
        let (a, b) = (foot, foot.neighbour(Face::North));
        assert_eq!([w.loader.block(a), w.loader.block(b)], beds);
        let spot = w.game.room_around_bed(&w.loader, foot).unwrap();
        assert_eq!(spot.y, 65, "{name}: on the bed instead");
    }
}

#[test]
fn a_slab_takes_the_place_of_the_grass_aimed_at() {
    let mut w = world();
    let grass = CELL.neighbour(Face::South);
    put_block(&mut w, CELL, "strata:stone_slab");
    put_block(&mut w, grass, "strata:tall_grass");
    lay(
        &mut w,
        RayHit::middle(grass, Face::North),
        "strata:stone_slab",
    );
    assert_eq!(name_at(&w, CELL), "strata:stone_slab", "left as it was");
    assert!(name_at(&w, grass).starts_with("strata:stone_slab"));
}
