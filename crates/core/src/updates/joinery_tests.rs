//! Doors, trapdoors, fences, ladders, signs, tables: how they are laid and joined.
#![allow(clippy::unwrap_used)]

use super::tests::{GROUND, Plane, at, content, id, updates};
use super::*;
use crate::content::{Axis, DoorState, Form, FormKind, StairsState};
use crate::raycast::RayHit;
use crate::shape::{Model, Shape};

const NORTH: f32 = 0.0;

fn form(block: BlockId) -> Form {
    content().blocks.get(block).unwrap().form.unwrap()
}

fn form_at(world: &Plane, pos: BlockPos) -> Form {
    form(world.block(pos).unwrap())
}

fn put(world: &mut Plane, pos: BlockPos, block: BlockId) {
    updates().set_block(world, pos, block, &mut Vec::new());
}

/// What `name` becomes laid at `pos` from a click on `face` at `at` of its neighbour.
fn laid(world: &Plane, pos: BlockPos, name: &str, face: Face, click: [u8; 3]) -> Option<BlockId> {
    let hit = RayHit {
        block: pos.neighbour(face.opposite()),
        face,
        at: click,
    };
    UpdateRules::new(content()).placed_variant(id(name), Laying::new(hit, NORTH), |side| {
        cell(world, pos.neighbour(side))
    })
}

fn door(world: &Plane, pos: BlockPos, click: [u8; 3]) -> DoorState {
    let block = laid(world, pos, "strata:oak_door", Face::Up, click).unwrap();
    form(block).door().unwrap()
}

#[test]
fn a_hinge_goes_to_the_wall_the_other_door_or_the_click() {
    let mut world = Plane::new();
    let here = at(0, GROUND, 0);
    let ahead = door(&world, here, [2, 16, 8]);
    assert_eq!(
        (ahead.side, ahead.open, ahead.upper),
        (Face::South, false, false)
    );
    assert_eq!(ahead.hinge(), Face::West, "clicked on the left");
    assert_eq!(door(&world, here, [14, 16, 8]).hinge(), Face::East);
    let stone = world.stone;
    put(&mut world, at(-1, GROUND, 0), stone);
    assert_eq!(
        door(&world, here, [14, 16, 8]).hinge(),
        Face::West,
        "the wall"
    );
    // A second door to the east of the first: its hinge goes away from it.
    let first = laid(&world, here, "strata:oak_door", Face::Up, [2, 16, 8]).unwrap();
    put(&mut world, here, first);
    let second = door(&world, at(1, GROUND, 0), [2, 16, 8]);
    assert_eq!(second.hinge(), Face::East);
    assert!(second.pairs_with(form(first).door().unwrap()));
}

/// Out in the open, the first hinge is only where one clicked: the second door follows
/// it, on either side.
#[test]
fn doors_side_by_side_open_together_wherever_the_first_was_clicked() {
    let here = at(0, GROUND, 0);
    for click in [[2, 16, 8], [14, 16, 8]] {
        for beside in [-1, 1] {
            let mut world = Plane::new();
            let first = laid(&world, here, "strata:oak_door", Face::Up, click).unwrap();
            put(&mut world, here, first);
            for second in [[2, 16, 8], [14, 16, 8]] {
                let second = door(&world, at(beside, GROUND, 0), second);
                assert!(second.pairs_with(form(first).door().unwrap()), "{click:?}");
            }
        }
    }
}

#[test]
fn a_door_stands_on_the_floor_and_falls_with_it() {
    let mut world = Plane::new();
    assert_eq!(
        laid(
            &world,
            at(0, GROUND + 3, 0),
            "strata:oak_door",
            Face::Up,
            [8; 3]
        ),
        None
    );
    let here = at(0, GROUND, 0);
    put(&mut world, here, id("strata:oak_door"));
    let mut sim = updates();
    sim.set_block(
        &mut world,
        at(0, GROUND - 1, 0),
        BlockId::AIR,
        &mut Vec::new(),
    );
    assert_eq!(world.block(here), Some(BlockId::AIR));
    assert_eq!(sim.take_popped(), vec![(here, id("strata:oak_door"))]);
}

#[test]
fn ladders_and_wall_signs_hang_on_a_wall_only() {
    let mut world = Plane::new();
    let here = at(0, GROUND + 2, 0);
    let ladder = |world: &Plane, face| laid(world, here, "strata:oak_ladder", face, [8; 3]);
    assert_eq!(ladder(&world, Face::South), None, "in the air");
    let stone = world.stone;
    let wall = at(1, GROUND + 2, 0);
    put(&mut world, wall, stone);
    // Clicked elsewhere, it still finds the wall.
    for face in [Face::West, Face::Up] {
        let hung = ladder(&world, face).unwrap();
        assert_eq!(form(hung).back(), Some(Face::East));
    }
    let ladder = ladder(&world, Face::West).unwrap();
    put(&mut world, here, ladder);
    let mut sim = updates();
    sim.set_block(&mut world, wall, BlockId::AIR, &mut Vec::new());
    assert_eq!(sim.take_popped(), vec![(here, ladder)]);
}

#[test]
fn a_sign_stands_on_the_floor_or_hangs_where_clicked() {
    let mut world = Plane::new();
    let here = at(0, GROUND, 0);
    let sign = |world: &Plane, face| {
        let laid = laid(world, here, "strata:oak_sign", face, [8; 3]).unwrap();
        form(laid).sign().unwrap()
    };
    let standing = sign(&world, Face::Up);
    assert_eq!((standing.front, standing.wall), (Face::South, false));
    let stone = world.stone;
    put(&mut world, at(-1, GROUND, 0), stone);
    let hung = sign(&world, Face::East);
    assert_eq!((hung.front, hung.wall), (Face::East, true));
}

#[test]
fn fences_join_fences_gates_and_whole_sides() {
    let mut world = Plane::new();
    let (fence, y) = (id("strata:oak_fence"), GROUND);
    let links = |world: &Plane, x| form_at(world, at(x, y, 0)).state;
    put(&mut world, at(0, y, 0), fence);
    put(&mut world, at(1, y, 0), id("strata:birch_fence"));
    assert_eq!((links(&world, 0), links(&world, 1)), (0b0100, 0b1000));
    let gate = id("strata:oak_fence_gate");
    put(&mut world, at(-1, y, 0), gate);
    assert_eq!(links(&world, 0), 0b1100, "the gate's post");
    let across = form(gate).with(
        crate::content::GateState {
            side: Face::East,
            open: false,
        }
        .code(),
    );
    put(&mut world, at(-1, y, 0), across);
    assert_eq!(links(&world, 0), 0b0100, "not its leaves");
    put(&mut world, at(0, y, 1), id("strata:oak_slab"));
    assert_eq!(links(&world, 0), 0b0100, "nor a slab");
    let shut = content().blocks.get(fence).unwrap();
    assert!(
        shut.barrier().barrier().all(|b| b.max[1] == 24),
        "too high to jump"
    );
}

#[test]
fn an_open_gate_lets_through_and_swings_away() {
    let gate = form(id("strata:oak_fence_gate"));
    let open = form(gate.toggled(Face::South).unwrap());
    let state = open.gate().unwrap();
    assert!(state.open && open.is_open());
    assert_eq!(state.side, Face::South);
    assert!(
        content()
            .blocks
            .get(open.with(open.state))
            .unwrap()
            .barrier()
            .is_empty()
    );
    let shut = form(open.toggled(Face::North).unwrap());
    assert!(!shut.is_open());
    // Seen from its side, it swings the way it is set.
    let seen_aside = form(gate.toggled(Face::East).unwrap());
    assert_eq!(seen_aside.gate().unwrap().side, Face::North);
}

#[test]
fn a_trapdoor_closes_the_half_clicked() {
    let world = Plane::new();
    let trap = |face, click| {
        let block = laid(&world, at(0, 80, 0), "strata:oak_trapdoor", face, click).unwrap();
        form(block)
    };
    let low = trap(Face::Up, [8, 16, 8]);
    assert!(!low.trapdoor().unwrap().top);
    let high = trap(Face::East, [16, 12, 8]);
    let state = high.trapdoor().unwrap();
    assert_eq!((state.top, state.side), (true, Face::West));
    let open = high.toggled(Face::North).unwrap();
    let def = content().blocks.get(open).unwrap();
    assert_eq!(def.shape, Shape::Model(Model::Panel(Face::West)));
    assert_eq!(
        def.climb(),
        Some(crate::physics::Climb::AboveLadder(Face::West))
    );
}

#[test]
fn chains_follow_the_clicked_face_and_hold_a_lantern() {
    let mut world = Plane::new();
    let here = at(0, 80, 0);
    let axis = |face| {
        let laid = laid(&world, here, "strata:chain", face, [8; 3]).unwrap();
        content()
            .blocks
            .get(laid)
            .unwrap()
            .orientation
            .unwrap()
            .axis
    };
    assert_eq!(
        (axis(Face::Down), axis(Face::East), axis(Face::South)),
        (Axis::Y, Axis::X, Axis::Z)
    );
    put(&mut world, here, id("strata:chain"));
    let lantern = laid(&world, at(0, 79, 0), "strata:lantern", Face::Down, [8; 3]);
    assert!(
        lantern.is_some_and(|b| b != id("strata:lantern")),
        "hanging"
    );
}

#[test]
fn tables_join_and_nothing_else_does() {
    let mut world = Plane::new();
    put(&mut world, at(0, GROUND, 0), id("strata:oak_table"));
    put(&mut world, at(0, GROUND, 1), id("strata:fir_table"));
    let stone = world.stone;
    put(&mut world, at(1, GROUND, 0), stone);
    assert_eq!(form_at(&world, at(0, GROUND, 0)).state, 0b0010);
}

/// Stairs rest on no support: the forms before joinery are laid as ever.
#[test]
fn older_forms_need_no_support() {
    let world = Plane::new();
    let laid = laid(
        &world,
        at(0, 90, 0),
        "strata:oak_stairs",
        Face::Up,
        [8, 16, 8],
    )
    .unwrap();
    assert_eq!(form(laid).kind, FormKind::Stairs);
    assert_eq!(StairsState::from_code(form(laid).state).rise, Face::North);
}

#[test]
fn water_flows_around_joinery_not_through_it() {
    let rules = UpdateRules::new(content());
    let gate = form(id("strata:oak_fence_gate"))
        .toggled(Face::North)
        .unwrap();
    for block in [
        gate,
        id("strata:oak_door"),
        id("strata:white_carpet"),
        id("strata:oak_ladder"),
    ] {
        assert!(
            !rules.is_open(Cell::Block(block)),
            "{:?}",
            content().blocks.identifier(block)
        );
    }
}
