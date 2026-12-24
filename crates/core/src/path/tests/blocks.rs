//! Each shape of block across the lane.

use super::*;
use crate::content::Face;
use crate::physics::Climb;
use crate::shape::{Model, Shape, WallShape};

fn shaped(shape: Shape) -> PathBlock {
    PathBlock {
        shape,
        ..PathBlock::AIR
    }
}

/// The lane with `block` across it, at x = 5.
fn across(y: i32, block: PathBlock) -> World {
    World::lane().fill([5, y, 0], [5, y, 1], block)
}

#[test]
fn it_jumps_on_one_block_but_not_on_two() {
    let route = along(&across(0, PathBlock::WALL), &cow());
    assert!(route.end == End::Reached && has(&route, Step::Jump));
    assert!(has(&route, Step::Drop), "{route:?}");
    let two = across(0, PathBlock::WALL).fill([5, 1, 0], [5, 1, 1], PathBlock::WALL);
    assert_eq!(along(&two, &cow()).end, End::Nearest);
    let horse = species((1.4, 1.6), "jump: 2.3, path: (fall: 6)");
    assert_eq!(along(&two, &horse).end, End::Reached);
    let snail = species((0.5, 0.4), "jump: 0");
    assert_eq!(along(&across(0, PathBlock::WALL), &snail).end, End::Nearest);
}

#[test]
fn a_low_ceiling_stops_the_jump_and_the_tall() {
    let low = across(0, PathBlock::WALL).fill([4, 2, 0], [5, 2, 1], PathBlock::WALL);
    assert_eq!(along(&low, &cow()).end, End::Nearest, "no room to jump");
    let beam = across(1, PathBlock::WALL);
    assert_eq!(along(&beam, &zombie()).end, End::Nearest);
    let calf = species((0.45, 0.7), "");
    assert_eq!(along(&beam, &calf).end, End::Reached, "a young one passes");
}

#[test]
fn it_walks_on_slabs_stairs_and_carpets_without_jumping() {
    let slab = shaped(Shape::LOWER_HALF);
    let carpet = shaped(Shape::Model(Model::Carpet));
    // Going up towards the east: the half of the cell at x = 1 is high.
    let stairs = shaped(Shape::Octants(0b1010_1111));
    let steps = across(0, stairs)
        .fill([6, 0, 0], [6, 0, 1], PathBlock::WALL)
        .fill([6, 1, 0], [6, 1, 1], stairs)
        .fill([7, 0, 0], [11, 1, 1], PathBlock::WALL);
    for world in [across(0, slab), across(0, carpet)] {
        let route = along(&world, &cow());
        assert!(route.end == End::Reached && !has(&route, Step::Jump));
    }
    for walker in [cow(), species((0.9, 1.4), "jump: 0")] {
        let route = go(&steps, &walker, [0.5, 0.0, 0.5], to(9.5, 2.0, 0.5));
        assert_eq!(route.end, End::Reached);
        assert!(!has(&route, Step::Jump), "{route:?}");
    }
    let upper = across(1, shaped(Shape::UPPER_HALF));
    assert_eq!(along(&upper, &cow()).end, End::Reached, "1.5 blocks high");
    assert_eq!(along(&upper, &zombie()).end, End::Nearest);
}

#[test]
fn fences_walls_and_gates_are_too_high_even_from_a_slab() {
    let fence = shaped(Shape::Model(Model::Fence(3)));
    let wall = shaped(Shape::Wall(WallShape {
        links: 3,
        post: true,
        raised: false,
    }));
    let gate = |open| {
        shaped(Shape::Model(Model::Gate {
            side: Face::East,
            open,
        }))
    };
    for block in [fence, wall, gate(false)] {
        let world = across(0, block);
        assert_eq!(along(&world, &cow()).end, End::Nearest, "{block:?}");
        let raised = world.fill([4, 0, 0], [4, 0, 1], shaped(Shape::LOWER_HALF));
        assert_eq!(along(&raised, &cow()).end, End::Nearest, "{block:?}");
    }
    let narrow = species((0.6, 1.4), "");
    assert_eq!(along(&across(0, gate(true)), &narrow).end, End::Reached);
}

#[test]
fn trapdoors_are_floors_when_shut_and_holes_when_open() {
    let panel = |side| shaped(Shape::Model(Model::Panel(side)));
    let pit = |lid| {
        World::lane()
            .fill([5, -9, 0], [6, -1, 1], PathBlock::AIR)
            .fill([5, -1, 0], [6, -1, 1], lid)
    };
    assert_eq!(along(&pit(panel(Face::Up)), &zombie()).end, End::Reached);
    assert_eq!(along(&pit(panel(Face::North)), &zombie()).end, End::Nearest);
}

fn door(open: bool) -> PathBlock {
    let leaf = |side| Shape::Model(Model::Panel(side));
    PathBlock {
        shape: leaf(if open { Face::North } else { Face::West }),
        opened: (!open).then_some(leaf(Face::North)),
        ..PathBlock::AIR
    }
}

#[test]
fn doors_stop_those_who_cannot_open_them() {
    let doorway = |open| {
        World::lane()
            .fill([5, 0, 0], [5, 4, 1], PathBlock::WALL)
            .fill([5, 0, 0], [5, 1, 0], door(open))
    };
    assert_eq!(along(&doorway(true), &zombie()).end, End::Reached);
    assert_eq!(along(&doorway(false), &zombie()).end, End::Nearest);
    let villager = species((0.6, 1.8), "path: (doors: Some(2))");
    let route = along(&doorway(false), &villager);
    assert_eq!(route.end, End::Reached);
    let doors: Vec<_> = route.points.iter().filter_map(|point| point.door).collect();
    assert!(doors.iter().all(|door| (door.x, door.z) == (5, 0)));
    assert!(!doors.is_empty());
    assert!(!along(&doorway(true), &villager).points[0].at.is_nan());
}

#[test]
fn drops_are_taken_as_far_as_is_safe() {
    let cliff = |depth: i32| World::lane().fill([5, -depth, 0], [11, -1, 1], PathBlock::AIR);
    let down = |depth: i32, walker: &Walker| {
        let goal = to(9.5, f64::from(-depth), 0.5);
        go(&cliff(depth), walker, [0.5, 0.0, 0.5], goal).end
    };
    assert_eq!(down(3, &cow()), End::Reached);
    assert_eq!(down(4, &cow()), End::Nearest);
    assert_eq!(
        down(8, &species((0.9, 1.4), "path: (fall: 8)")),
        End::Reached
    );
}

#[test]
fn wide_bodies_need_wide_ways() {
    let gap = |width: i32| {
        World::default()
            .fill([5, 0, -60], [5, 3, 60], PathBlock::WALL)
            .fill([5, 0, 0], [5, 3, width - 1], PathBlock::AIR)
    };
    let spider = species((1.4, 0.9), "");
    let cross =
        |width, walker: &Walker| go(&gap(width), walker, [1.0, 0.0, 1.0], to(9.0, 0.0, 1.0)).end;
    assert_ne!(cross(1, &spider), End::Reached);
    assert_eq!(cross(2, &spider), End::Reached);
    assert_eq!(cross(1, &cow()), End::Reached);
}

#[test]
fn ladders_and_walls_are_climbed_by_those_who_can() {
    let ladder = PathBlock {
        climb: Some(Climb::Side(Face::East)),
        ..shaped(Shape::Model(Model::Ladder(Face::East)))
    };
    let ledge = World::lane().fill([5, 0, 0], [11, 3, 1], PathBlock::WALL);
    let up = |world: &World, walker: &Walker| go(world, walker, [0.5, 0.0, 0.5], to(9.5, 4.0, 0.5));
    let climber = |how: &str| species((0.6, 0.9), &format!("path: (climbs: {how})"));
    let laddered = World::lane()
        .fill([5, 0, 0], [11, 3, 1], PathBlock::WALL)
        .fill([4, 0, 0], [4, 3, 0], ladder);
    assert_eq!(up(&laddered, &cow()).end, End::Nearest);
    let route = up(&laddered, &climber("Ladders"));
    assert!(
        route.end == End::Reached && has(&route, Step::Climb),
        "{route:?}"
    );
    assert_eq!(up(&ledge, &climber("Ladders")).end, End::Nearest);
    let route = up(&ledge, &climber("Walls"));
    assert!(
        route.end == End::Reached && has(&route, Step::Climb),
        "{route:?}"
    );
    let down = go(
        &laddered,
        &climber("Ladders"),
        [9.5, 4.0, 0.5],
        to(0.5, 0.0, 0.5),
    );
    assert_eq!(down.end, End::Reached, "{down:?}");
}
