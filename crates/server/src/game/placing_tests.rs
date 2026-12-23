#![allow(clippy::unwrap_used)]

use super::storage_tests::{item, put, survival};
use super::tests::{block, place, wait, world};
use super::*;
use strata_core::content::{BlockId, Face};

const GROUND: BlockPos = BlockPos { x: 11, y: 63, z: 8 };

/// Signs, shelves, paintings, banners, doors, beds, torches, ropes… every block of the pack.
#[test]
fn only_plants_that_give_way_liquids_and_fire_are_placed_over() {
    let mut w = world();
    let cell = GROUND.neighbour(Face::Up);
    let blocks: Vec<BlockId> = (w.content.blocks.iter()).map(|(id, _, _)| id).collect();
    for kind in blocks {
        assert!(w.loader.set_block(cell, kind));
        let rules = &w.game.rules;
        let gives_way = kind == BlockId::AIR
            || rules.is_replaceable(kind)
            || rules.liquid(kind).is_some()
            || rules.updates().fire(kind).is_some();
        let name = w.content.blocks.identifier(kind).unwrap().to_string();
        let target = w.game.placement_target(&w.loader, GROUND, Face::Up);
        assert_eq!(target.is_some(), gives_way, "{name}");
    }
}

#[test]
fn a_bucket_or_a_block_leaves_a_torch_where_it_is() {
    let mut w = survival();
    let cell = GROUND.neighbour(Face::Up);
    let torch = block(&w.content, "strata:torch");
    assert!(w.loader.set_block(cell, torch));
    put(&mut w, 0, "strata:water_bucket", 1);
    let water = item(&w, "strata:water_bucket");
    let poured = w.game.use_item(&mut w.loader, water, GROUND, Face::Up);
    assert!(poured.is_empty());
    assert_eq!(w.game.held_item(), Some(water), "still full");
    wait(&mut w, 5);
    let stone = block(&w.content, "strata:stone");
    put(&mut w, 0, "strata:stone", 1);
    place(&mut w, GROUND, Face::Up, stone);
    assert_eq!(w.loader.block(cell), Some(torch));
}
