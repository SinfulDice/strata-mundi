//! Lava, water and air.

use super::*;

#[test]
fn lava_is_never_crossed_and_gone_around_with_some_room() {
    let river = World::lane().fill([5, -1, 0], [5, -1, 1], LAVA);
    assert_eq!(along(&river, &zombie()).end, End::Nearest);
    let pool = World::default().fill([4, -1, -3], [6, -1, 3], LAVA);
    let route = go(&pool, &zombie(), [0.5, 0.0, 0.5], to(10.5, 0.0, 0.5));
    assert_eq!(route.end, End::Reached);
    let mut from = DVec3::new(0.5, 0.0, 0.5);
    for point in &route.points {
        for part in 0..=20 {
            let feet = from.lerp(point.at, f64::from(part) / 20.0);
            let over = (3.4..7.6).contains(&feet.x) && (-3.6..4.6).contains(&feet.z);
            assert!(!over, "a block away at least: {feet}");
        }
        from = point.at;
    }
    let only = World::lane().fill([5, -1, 0], [5, -1, 0], LAVA);
    assert_eq!(along(&only, &zombie()).end, End::Reached, "no other way");
}

#[test]
fn nobody_falls_into_lava_and_a_wall_that_hurts_is_kept_away_from() {
    let pit = World::lane()
        .fill([5, -3, 0], [6, -1, 1], PathBlock::AIR)
        .fill([5, -3, 0], [6, -3, 1], LAVA);
    assert_eq!(along(&pit, &cow()).end, End::Nearest);
    let thorns = PathBlock {
        harm: true,
        ..PathBlock::WALL
    };
    let world = World::default().fill([5, 0, 0], [5, 0, 0], thorns);
    let route = go(&world, &cow(), [0.5, 0.0, 0.5], to(10.5, 0.0, 0.5));
    let aside = route.points.iter().map(|point| (point.at.z - 0.5).abs());
    assert!(aside.fold(0.0, f64::max) >= 2.0, "{route:?}");
}

fn lake(depth: i32) -> World {
    World::lane().fill([4, -depth, 0], [7, -1, 1], WATER)
}

#[test]
fn water_is_swum_waded_or_walked_under_as_the_species_does() {
    let swims = along(&lake(4), &cow());
    assert!(swims.end == End::Reached && has(&swims, Step::Swim));
    let lowest = |route: &Route| (route.points.iter()).fold(0.0, |y: f64, p| y.min(p.at.y));
    assert!((-1.5..0.0).contains(&lowest(&swims)), "{swims:?}");
    let sinks = along(&lake(4), &zombie());
    assert!(
        sinks.end == End::Reached && lowest(&sinks) == -4.0,
        "{sinks:?}"
    );
    let dry = species((0.9, 1.4), "path: (deep_water: false)");
    assert_eq!(along(&lake(4), &dry).end, End::Nearest);
    assert_eq!(along(&lake(1), &dry).end, End::Reached, "only its feet wet");
    let drowns = species((0.6, 1.95), "floats: false");
    assert_eq!(along(&lake(4), &drowns).end, End::Nearest);
}

#[test]
fn a_bridge_is_worth_a_small_detour() {
    let pond = World::default().fill([4, -3, -9], [8, -1, 9], WATER).fill(
        [4, -1, 4],
        [8, -1, 4],
        PathBlock::WALL,
    );
    let route = go(&pond, &cow(), [0.5, 0.0, 0.5], to(12.5, 0.0, 0.5));
    assert!(!has(&route, Step::Swim), "{route:?}");
    let tough = species((0.9, 1.4), "path: (water: 1)");
    let route = go(&pond, &tough, [0.5, 0.0, 0.5], to(12.5, 0.0, 0.5));
    assert!(has(&route, Step::Swim), "{route:?}");
}

#[test]
fn a_swimmer_goes_around_in_three_dimensions_and_stays_in_the_water() {
    let fish = species((0.5, 0.4), "movement: Water, breathes: Water, swim: 3");
    let tank = World::default().fill([0, -8, 0], [12, -1, 3], WATER).fill(
        [6, -6, 0],
        [6, 0, 3],
        PathBlock::WALL,
    );
    let route = go(&tank, &fish, [1.5, -1.8, 1.5], to(11.5, -1.8, 1.5));
    assert_eq!(route.end, End::Reached);
    let deepest = (route.points.iter()).fold(0.0, |y: f64, p| y.min(p.at.y));
    assert!((-8.0..-6.4).contains(&deepest), "under the wall: {route:?}");
    let out = go(&tank, &fish, [1.5, -1.8, 1.5], to(-5.5, 0.0, 1.5));
    assert_eq!(out.end, End::Nearest);
    assert!(out.last().unwrap().x > 0.0);
    let dry = DVec3::new(-5.5, 0.0, 1.5);
    assert!(find(&tank, &fish, dry, &to(1.5, -2.0, 1.5), &LIMITS, || false).is_none());
}

#[test]
fn a_flyer_goes_over_walls_and_not_through_water() {
    let bat = species((0.5, 0.5), "movement: Air, fly: 5");
    let world = World::lane()
        .fill([5, 0, 0], [5, 6, 1], PathBlock::WALL)
        .fill([-3, 5, -1], [12, 9, -1], PathBlock::WALL)
        .fill([-3, 5, 2], [12, 9, 2], PathBlock::WALL)
        .fill([-3, 9, 0], [12, 9, 1], WATER);
    let route = go(&world, &bat, [0.5, 1.0, 0.5], to(9.5, 1.0, 0.5));
    assert_eq!(route.end, End::Reached);
    let highest = (route.points.iter()).fold(0.0, |y: f64, p| y.max(p.at.y));
    assert!((7.0..8.4).contains(&highest), "{route:?}");
}

#[test]
fn what_is_not_loaded_is_a_wall() {
    use crate::chunk::Column;
    use crate::coords::ColumnPos;
    use std::sync::Arc;
    let blocks = Arc::new(PathBlocks::default());
    let start = DVec3::new(8.5, 100.0, 8.5);
    let bat = species((0.5, 0.5), "movement: Air, fly: 5");
    let region = |last: i32| {
        Region::around(start, 40.0, (blocks.clone(), 1000), |pos: ColumnPos| {
            (pos.x <= last).then(|| Arc::new(Column::empty(pos)))
        })
    };
    let goal = to(24.5, 100.0, 8.5);
    let ends = [1, 0].map(|last| {
        let route = find(&region(last), &bat, start, &goal, &LIMITS, || false).unwrap();
        (route.end == End::Reached, route.last().unwrap().x < 16.0)
    });
    assert_eq!(ends, [(true, false), (false, true)]);
}

#[test]
fn a_wall_put_across_a_long_swim_is_noticed() {
    let lake = || World::default().fill([2, -4, -12], [16, -1, 12], WATER);
    let swims = species((0.9, 1.4), "path: (water: 1)");
    let sinks = species(
        (0.6, 1.95),
        "breathes: Anything, floats: false, path: (water: 1)",
    );
    for walker in [swims, sinks] {
        let route = go(&lake(), &walker, [0.5, 0.0, 0.5], to(18.5, 0.0, 0.5));
        assert!(has(&route, Step::Swim), "{route:?}");
        let walled = lake().fill([9, -4, -12], [9, 2, 12], PathBlock::WALL);
        let feet = DVec3::new(0.5, 0.0, 0.5);
        assert!(!route.holds(&walled, &walker, feet, 0, usize::MAX));
    }
}

#[test]
fn water_breaks_any_fall_and_nothing_else_does() {
    let cliff = |bottom| {
        World::lane()
            .fill([5, -12, 0], [11, -1, 1], PathBlock::AIR)
            .fill([5, -12, 0], [11, -11, 1], bottom)
    };
    let down = |bottom, walker: &Walker| {
        let goal = to(9.5, -11.0, 0.5);
        go(&cliff(bottom), walker, [0.5, 0.0, 0.5], goal).end
    };
    assert_eq!(down(WATER, &cow()), End::Reached);
    assert_eq!(down(PathBlock::WALL, &cow()), End::Nearest);
    assert_eq!(down(LAVA, &cow()), End::Nearest);
}

#[test]
fn a_door_that_does_not_open_is_given_up() {
    let leaf = |side| crate::shape::Shape::Model(crate::shape::Model::Panel(side));
    let door = PathBlock {
        shape: leaf(crate::content::Face::West),
        opened: Some(leaf(crate::content::Face::North)),
        ..PathBlock::AIR
    };
    let world = World::lane()
        .fill([5, 0, 0], [5, 4, 1], PathBlock::WALL)
        .fill([5, 0, 0], [5, 1, 0], door);
    let guest = species((0.6, 1.8), "path: (doors: Some(2))");
    let route = along(&world, &guest);
    let mut follow = Follow::new(route, DVec3::new(0.5, 0.0, 0.5));
    let mut body = crate::physics::Body::at(DVec3::new(4.0, 0.0, 0.5));
    body.on_ground = true;
    let ends = (0..100).find_map(|_| match follow.step(&body, &guest, 2.0, &world) {
        Progress::Stuck => Some(true),
        _ => None,
    });
    assert_eq!(ends, Some(true));
}
