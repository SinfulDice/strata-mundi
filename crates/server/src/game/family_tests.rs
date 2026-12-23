//! Slabs, stairs and walls as the server places, breaks, saves and teaches them.

use super::tests::{World, block, hold, mine, place, wait, world};
use super::*;
use crate::save::{BlockNames, RegionStore};
use std::sync::Arc;
use strata_core::chunk::Column;
use strata_core::content::{Content, Corner, Face, StairsState};
use strata_core::coords::ColumnPos;
use strata_core::pack::PackSet;
use strata_core::raycast::RayHit;

const GROUND: BlockPos = BlockPos { x: 11, y: 63, z: 8 };
const CELL: BlockPos = BlockPos { x: 11, y: 64, z: 8 };

pub(super) fn lay(w: &mut World, hit: RayHit, name: &str) -> Vec<BlockChange> {
    wait(w, 3);
    let block = block(&w.content, name);
    hold(w, w.game.rules.block_item(block));
    w.game.place_block(&mut w.loader, hit, block)
}

pub(super) fn name_at(w: &World, pos: BlockPos) -> String {
    let block = w.loader.block(pos).unwrap();
    w.content.blocks.identifier(block).unwrap().to_string()
}

fn stairs_at(w: &World, pos: BlockPos) -> StairsState {
    let block = w.content.blocks.get(w.loader.block(pos).unwrap()).unwrap();
    block.form.unwrap().stairs().unwrap()
}

#[test]
fn two_slabs_make_a_block_that_gives_two_back() {
    let mut w = world();
    lay(&mut w, RayHit::middle(GROUND, Face::Up), "strata:oak_slab");
    assert_eq!(name_at(&w, CELL), "strata:oak_slab");
    lay(&mut w, RayHit::middle(CELL, Face::Up), "strata:oak_slab");
    assert_eq!(name_at(&w, CELL), "strata:oak_slab__double");
    assert_eq!(w.loader.block(CELL.neighbour(Face::Up)), Some(BlockId::AIR));
    w.game.set_mode(GameMode::Survival);
    hold(&mut w, None);
    wait(&mut w, 3);
    assert!(!mine(&mut w, CELL).is_empty());
    let count: u32 = (w.game.ecs.drops.iter())
        .map(|(_, drop)| u32::from(drop.stack.count))
        .sum();
    assert_eq!(count, 2);
}

#[test]
fn the_height_aimed_at_chooses_the_half() {
    let mut w = world();
    let stone = block(&w.content, "strata:stone");
    place(&mut w, GROUND, Face::Up, stone);
    let side = |y| RayHit {
        at: [8, y, 16],
        ..RayHit::middle(CELL, Face::South)
    };
    lay(&mut w, side(12), "strata:stone_slab");
    let front = CELL.neighbour(Face::South);
    assert_eq!(name_at(&w, front), "strata:stone_slab__top");
    // The lower half is still free: aimed from the stone behind, it fills up.
    lay(&mut w, side(3), "strata:stone_slab");
    assert_eq!(name_at(&w, front), "strata:stone_slab__double");
}

#[test]
fn stairs_rise_where_the_player_looks_and_join() {
    let mut w = world();
    w.game.set_look([0.0, 0.0]);
    lay(
        &mut w,
        RayHit::middle(GROUND, Face::Up),
        "strata:oak_stairs",
    );
    assert_eq!(stairs_at(&w, CELL).rise, Face::North);
    w.game.set_look([std::f32::consts::FRAC_PI_2, 0.0]);
    let behind = GROUND.neighbour(Face::North);
    lay(
        &mut w,
        RayHit::middle(behind, Face::Up),
        "strata:oak_stairs",
    );
    assert_eq!(stairs_at(&w, CELL.neighbour(Face::North)).rise, Face::East);
    assert_eq!(stairs_at(&w, CELL).corner, Corner::OuterRight);
}

#[test]
fn a_slab_may_go_under_the_feet_of_nobody() {
    let mut w = world();
    let below = BlockPos::new(8, 63, 8);
    let laid = lay(&mut w, RayHit::middle(below, Face::Up), "strata:oak_slab");
    assert!(laid.is_empty(), "the player stands there");
}

#[test]
fn torches_stand_on_upper_halves() {
    let mut w = world();
    let hit = RayHit::middle(GROUND, Face::Up);
    lay(&mut w, hit, "strata:stone_slab");
    let on_slab = RayHit::middle(CELL, Face::Up);
    assert!(lay(&mut w, on_slab, "strata:torch").is_empty());
    let top = block(&w.content, "strata:stone_slab__top");
    w.game.set_block(&mut w.loader, CELL, top, &mut Vec::new());
    let laid = lay(&mut w, on_slab, "strata:torch");
    assert!(!laid.is_empty());
}

#[test]
fn a_form_learnt_is_learnt_in_every_material_with_one_message() {
    let mut w = world();
    w.game.set_mode(GameMode::Survival);
    w.game.set_recipe_discovery(true);
    let recipe = |name: &str| w.content.recipes.key(&name.parse().unwrap()).unwrap();
    let (oak, stone, wall) = (
        recipe("strata:oak_stairs"),
        recipe("strata:stone_stairs"),
        recipe("strata:stone_wall"),
    );
    w.game.take_messages();
    assert_eq!(w.game.learn_recipes(&[oak]), [oak], "only this one is told");
    assert!(w.game.knows(stone));
    assert!(!w.game.knows(wall));
    // A world saved before a material existed.
    w.game.set_known_recipes([oak].into());
    assert!(w.game.knows(stone));
}

/// The base pack without its families: the blocks of the worlds saved before them.
fn older_content() -> Content {
    let packs = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../assets/packs");
    let root = std::env::temp_dir().join(format!("strata-older-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&root);
    copy(&packs, &root);
    std::fs::remove_dir_all(root.join("strata/block_families")).unwrap();
    let packs = PackSet::discover(&root, &mut Vec::new());
    let content = Content::load(&packs, &PackSet::default()).0;
    std::fs::remove_dir_all(root).unwrap();
    content
}

fn copy(from: &std::path::Path, to: &std::path::Path) {
    std::fs::create_dir_all(to).unwrap();
    for entry in std::fs::read_dir(from).unwrap() {
        let entry = entry.unwrap();
        let target = to.join(entry.file_name());
        if entry.file_type().unwrap().is_dir() {
            copy(&entry.path(), &target);
        } else {
            std::fs::copy(entry.path(), target).unwrap();
        }
    }
}

fn names(content: &Content) -> Arc<BlockNames> {
    Arc::new(BlockNames::new(&content.blocks))
}

#[test]
fn older_worlds_keep_every_block_and_forms_are_saved() {
    let (old, new) = (older_content(), world().content);
    assert!(new.blocks.len() > old.blocks.len() + 1000);
    let saves = std::env::temp_dir().join(format!("strata-forms-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&saves);
    std::fs::create_dir_all(&saves).unwrap();
    let pos = ColumnPos { x: 0, z: 0 };
    let cell = |i: usize| ((i % 16) as u32, (i / 256) as i32, (i / 16 % 16) as u32);
    let fill = |content: &Content| {
        let mut column = Column::empty(pos);
        for i in 0..content.blocks.len() {
            let (x, y, z) = cell(i);
            column.set(x, y, z, BlockId(i as u16));
        }
        column
    };
    // Each content's blocks, read back with the new one.
    for content in [&old, &new] {
        let mut store = RegionStore::on_disk(saves.clone(), names(content));
        store.store(&fill(content));
        store.flush().unwrap();
        let column = RegionStore::on_disk(saves.clone(), names(&new)).load(pos);
        let column = column.unwrap();
        for (i, (_, name, _)) in content.blocks.iter().enumerate() {
            let (x, y, z) = cell(i);
            let read = column.get(x, y, z);
            assert_eq!(new.blocks.identifier(read), Some(name));
        }
    }
    std::fs::remove_dir_all(saves).unwrap();
}

#[test]
fn at_least_two_hundred_building_and_decoration_blocks_can_be_placed() {
    let mut w = world();
    let shelves = [
        "strata:building",
        "strata:colours",
        "strata:furniture",
        "strata:joinery",
    ];
    let items: Vec<BlockId> = (w.content.items.iter())
        .filter(|(_, _, item)| {
            let category = item.category.as_ref().map(ToString::to_string);
            category.is_some_and(|c| shelves.contains(&c.as_str()))
        })
        .filter_map(|(_, _, item)| match item.kind {
            strata_core::content::ItemKind::Block(block) => Some(block),
            strata_core::content::ItemKind::Flat(_) => None,
        })
        .collect();
    let mut placed = 0;
    let mut refused = Vec::new();
    for block in items {
        w.loader.set_block(CELL, BlockId::AIR);
        w.loader.set_block(CELL.neighbour(Face::Up), BlockId::AIR);
        wait(&mut w, 2);
        if place(&mut w, GROUND, Face::Up, block).is_empty() {
            refused.push(w.content.blocks.identifier(block).unwrap().to_string());
        } else {
            placed += 1;
        }
    }
    assert!(placed >= 200, "only {placed}, refused: {refused:?}");
}
