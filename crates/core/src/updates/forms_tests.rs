#![allow(clippy::unwrap_used)]

use super::tests::{GROUND, Plane, at, content, id, updates};
use super::*;
use crate::content::{Corner, FormKind, StairsState, WallState};
use crate::raycast::RayHit;

fn stairs(rise: Face, corner: Corner) -> BlockId {
    let form = content().blocks.get(id("strata:oak_stairs")).unwrap().form;
    form.unwrap().with(
        StairsState {
            rise,
            top: false,
            corner,
        }
        .code(),
    )
}

fn wall_at(world: &Plane, pos: BlockPos) -> WallState {
    let block = world.block(pos).unwrap();
    content()
        .blocks
        .get(block)
        .unwrap()
        .form
        .unwrap()
        .wall()
        .unwrap()
}

fn put(world: &mut Plane, pos: BlockPos, block: BlockId) {
    updates().set_block(world, pos, block, &mut Vec::new());
}

#[test]
fn every_state_has_its_own_name_and_code() {
    for kind in [FormKind::Slab, FormKind::Stairs, FormKind::Wall] {
        for state in 0..kind.states() {
            match kind {
                FormKind::Stairs => assert_eq!(StairsState::from_code(state).code(), state),
                FormKind::Wall => assert_eq!(WallState::from_code(state).code(), state),
                FormKind::Slab => {}
            }
        }
    }
    let names = (content().blocks.iter()).filter(|(_, _, b)| b.form.is_some());
    assert!(names.count() > 1000);
}

#[test]
fn stairs_turn_corners() {
    let mut world = Plane::new();
    let (here, y) = (at(0, GROUND, 0), GROUND);
    put(&mut world, here, stairs(Face::North, Corner::Straight));
    // Behind (higher side), going west: an outer corner; on its left.
    put(
        &mut world,
        at(0, y, -1),
        stairs(Face::West, Corner::Straight),
    );
    assert_eq!(
        world.block(here),
        Some(stairs(Face::North, Corner::OuterLeft))
    );
    put(&mut world, at(0, y, -1), BlockId::AIR);
    assert_eq!(
        world.block(here),
        Some(stairs(Face::North, Corner::Straight))
    );
    // In front (lower side), going east: an inner corner on the right.
    put(
        &mut world,
        at(0, y, 1),
        stairs(Face::East, Corner::Straight),
    );
    assert_eq!(
        world.block(here),
        Some(stairs(Face::North, Corner::InnerRight))
    );
    // The same stairs going on at that side keep it straight.
    put(
        &mut world,
        at(1, y, 0),
        stairs(Face::North, Corner::Straight),
    );
    put(
        &mut world,
        at(-1, y, 0),
        stairs(Face::North, Corner::Straight),
    );
    assert_eq!(
        world.block(here),
        Some(stairs(Face::North, Corner::Straight))
    );
}

#[test]
fn walls_join_walls_and_whole_blocks() {
    let mut world = Plane::new();
    let wall = id("strata:cobblestone_wall");
    let y = GROUND;
    for x in 0..3 {
        put(&mut world, at(x, y, 0), wall);
    }
    let middle = wall_at(&world, at(1, y, 0));
    assert_eq!(
        (middle.links, middle.post),
        (0b1100, false),
        "straight: no post"
    );
    assert_eq!(wall_at(&world, at(0, y, 0)).links, 0b0100);
    let stone = world.stone;
    put(&mut world, at(0, y, -1), stone);
    assert_eq!(wall_at(&world, at(0, y, 0)).links, 0b0101);
    put(&mut world, at(1, y, 1), id("strata:oak_slab"));
    assert_eq!(wall_at(&world, at(1, y, 0)).links, 0b1100, "not to a slab");
    // A torch on top needs a post; a wall above raises the arms.
    put(&mut world, at(1, y + 1, 0), id("strata:torch"));
    assert!(wall_at(&world, at(1, y, 0)).post);
    put(&mut world, at(1, y + 1, 0), wall);
    let under = wall_at(&world, at(1, y, 0));
    assert!(under.post && under.raised);
    put(&mut world, at(1, y + 1, 0), BlockId::AIR);
    assert_eq!(wall_at(&world, at(1, y, 0)), middle);
}

#[test]
fn slabs_fill_their_cell_in_two_clicks() {
    let rules = UpdateRules::new(content());
    let (slab, target) = (id("strata:stone_slab"), at(0, 10, 0));
    let form = content().blocks.get(slab).unwrap().form.unwrap();
    let (bottom, top, double) = (form.with(0), form.with(1), form.with(2));
    let aim = |face, y| {
        let hit = RayHit {
            at: [8, y, 8],
            ..RayHit::middle(target, face)
        };
        rules.placed_variant(slab, Laying::new(hit, 0.0), |_| Cell::Block(BlockId::AIR))
    };
    assert_eq!(aim(Face::Up, 16), Some(bottom));
    assert_eq!(aim(Face::Down, 0), Some(top));
    assert_eq!(aim(Face::North, 12), Some(top));
    assert_eq!(aim(Face::North, 3), Some(bottom));
    let completed = |there: BlockId, at: BlockPos, face| {
        rules.completed_slab(slab, RayHit::middle(target, face), |pos| {
            Some(if pos == at { there } else { BlockId::AIR })
        })
    };
    assert_eq!(completed(bottom, target, Face::Up), Some((target, double)));
    assert_eq!(completed(top, target, Face::Up), None);
    let front = target.neighbour(Face::East);
    assert_eq!(completed(top, front, Face::East), Some((front, double)));
    assert_eq!(completed(id("strata:oak_slab"), target, Face::Up), None);
}

#[test]
fn torches_stand_on_upper_slabs_only() {
    let rules = UpdateRules::new(content());
    let form = content()
        .blocks
        .get(id("strata:stone_slab"))
        .unwrap()
        .form
        .unwrap();
    let on = |below: BlockId| {
        rules.is_supported(id("strata:torch"), |side| match side {
            Face::Down => Cell::Block(below),
            _ => Cell::Block(BlockId::AIR),
        })
    };
    assert_eq!(on(form.with(0)), Some(false));
    assert_eq!(on(form.with(1)), Some(true));
    assert_eq!(on(id("strata:stone_wall")), Some(true));
}

#[test]
fn liquids_stop_at_slabs() {
    let mut world = Plane::new();
    let slab = id("strata:stone_slab");
    let (source, ring) = (at(0, GROUND, 0), [(1, 0), (-1, 0), (0, 1), (0, -1)]);
    for (x, z) in ring {
        world.put(at(x, GROUND, z), slab);
    }
    let mut updates = updates();
    updates.set_block(&mut world, source, id("strata:water"), &mut Vec::new());
    for _ in 0..200 {
        updates.tick(&mut world, &mut Vec::new());
    }
    assert_eq!(world.fluid_cells(), [source]);
}
