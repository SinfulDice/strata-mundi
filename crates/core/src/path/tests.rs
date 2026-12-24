#![allow(clippy::unwrap_used)]

mod blocks;
mod media;

use super::*;
use crate::content::MobDef;
use crate::physics::Stature;
use glam::DVec3;
use std::collections::HashMap;

/// Flat ground whose top is at y = 0, and blocks put on or in it.
#[derive(Default)]
struct World(HashMap<(i32, i32, i32), PathBlock>);

impl Grid for World {
    fn block(&self, x: i32, y: i32, z: i32) -> PathBlock {
        let ground = if y < 0 {
            PathBlock::WALL
        } else {
            PathBlock::AIR
        };
        *self.0.get(&(x, y, z)).unwrap_or(&ground)
    }
}

const LAVA: PathBlock = PathBlock {
    liquid: 14,
    harm: true,
    ..PathBlock::AIR
};
const WATER: PathBlock = PathBlock {
    liquid: 14,
    ..PathBlock::AIR
};

impl World {
    fn fill(mut self, from: [i32; 3], to: [i32; 3], block: PathBlock) -> Self {
        for x in from[0]..=to[0] {
            for y in from[1]..=to[1] {
                for z in from[2]..=to[2] {
                    self.0.insert((x, y, z), block);
                }
            }
        }
        self
    }

    /// A lane two blocks wide along x, between two high walls, z = 0 and 1.
    fn lane() -> Self {
        let walls = [-1, 2].map(|z| ([-3, 0, z], [12, 4, z]));
        let ends = [([-3, 0, 0], [-3, 4, 1]), ([12, 0, 0], [12, 4, 1])];
        (walls.into_iter().chain(ends)).fold(Self::default(), |world, (from, to)| {
            world.fill(from, to, PathBlock::WALL)
        })
    }
}

fn species(size: (f64, f64), more: &str) -> Walker {
    let text = format!("Mob(health: 10, eyes: {}, walk: 2, run: 4, {more})", size.1);
    let def: MobDef = ron::from_str(&text).unwrap();
    let stature = Stature {
        width: size.0,
        height: size.1,
        eyes: size.1 * 0.9,
    };
    Walker::new(&def, stature).unwrap()
}

fn zombie() -> Walker {
    species((0.6, 1.95), "breathes: Anything, floats: false")
}

fn cow() -> Walker {
    species((0.9, 1.4), "")
}

const LIMITS: Limits = Limits {
    places: 4000,
    distance: 48.0,
};

fn to(x: f64, y: f64, z: f64) -> Goal {
    Goal::Reach {
        at: DVec3::new(x, y, z),
        within: 0.5,
    }
}

fn go(world: &World, walker: &Walker, from: [f64; 3], goal: Goal) -> Route {
    let route = find(world, walker, from.into(), &goal, &LIMITS, || false).unwrap();
    assert!(
        route.holds(world, walker, from.into(), 0, usize::MAX),
        "{route:?}"
    );
    route
}

/// Whether some point of the way has this step.
fn has(route: &Route, step: Step) -> bool {
    route.points.iter().any(|point| point.step == step)
}

/// Down the lane from x = 0.5 to 9.5.
fn along(world: &World, walker: &Walker) -> Route {
    let half = walker.width.ceil() / 2.0;
    go(world, walker, [0.5, 0.0, half], to(9.5, 0.0, half))
}

#[test]
fn open_ground_is_crossed_in_a_straight_line() {
    let route = go(
        &World::default(),
        &cow(),
        [0.3, 0.0, 0.7],
        to(20.5, 0.0, 7.5),
    );
    assert_eq!(route.end, End::Reached);
    assert_eq!(route.points.len(), 1, "{route:?}");
    assert!(route.searched < 60, "{}", route.searched);
}

#[test]
fn it_goes_around_a_wall_without_cutting_its_corners() {
    let world = World::default().fill([5, 0, -4], [5, 2, 4], PathBlock::WALL);
    for walker in [zombie(), cow(), species((1.4, 0.9), "")] {
        let route = go(&world, &walker, [0.5, 0.0, 0.5], to(10.5, 0.0, 0.5));
        assert_eq!(route.end, End::Reached);
        let mut from = DVec3::new(0.5, 0.0, 0.5);
        for point in &route.points {
            for part in 0..=40 {
                let feet = from.lerp(point.at, f64::from(part) / 40.0);
                let probe = probe::Probe::new(&world, &walker);
                let met = probe.look(&probe.body(feet));
                assert!(met.is_clear(), "{} at {feet}", walker.width);
            }
            from = point.at;
        }
    }
}

#[test]
fn out_of_reach_it_goes_as_near_as_it_can() {
    let world = World::default()
        .fill([8, 0, -2], [12, 3, 2], PathBlock::WALL)
        .fill([9, 0, -1], [11, 3, 1], PathBlock::AIR);
    let far = Limits {
        places: 100_000,
        distance: 16.0,
    };
    let goal = to(10.5, 0.0, 0.5);
    let start = DVec3::new(0.5, 0.0, 0.5);
    let route = find(&world, &cow(), start, &goal, &far, || false).unwrap();
    assert_eq!(route.end, End::Cut, "the ground goes on past the limit");
    let end = route.last().unwrap();
    assert!(end.distance(goal.center()) < 3.2, "{end}");
    assert!(!route.goes_on(&goal, end), "no use searching again there");

    // Shut in: everything was looked at.
    let room = World::lane().fill([6, 0, 0], [6, 3, 1], PathBlock::WALL);
    let route = along(&room, &zombie());
    assert_eq!(route.end, End::Nearest);
    assert!((5.0..6.0).contains(&route.last().unwrap().x), "{route:?}");
}

#[test]
fn a_far_goal_is_reached_in_several_goes() {
    let (world, walker) = (World::default(), cow());
    let goal = to(100.5, 0.0, 0.5);
    let mut feet = DVec3::new(0.5, 0.0, 0.5);
    let mut goes = 0;
    loop {
        let route = find(&world, &walker, feet, &goal, &LIMITS, || false).unwrap();
        goes += 1;
        if route.end == End::Reached {
            break;
        }
        assert!(route.goes_on(&goal, feet) && goes < 5);
        feet = route.last().unwrap();
    }
    assert!(goes >= 2);
}

#[test]
fn it_flees_away_even_when_the_way_out_is_not_straight() {
    let world = World::default().fill([-3, 0, -3], [-3, 3, 6], PathBlock::WALL);
    let from = DVec3::new(2.5, 0.0, 0.5);
    let goal = Goal::Flee {
        from,
        distance: 12.0,
    };
    let route = go(&world, &cow(), [0.5, 0.0, 0.5], goal);
    assert_eq!(route.end, End::Reached);
    assert!(route.last().unwrap().distance(from) >= 12.0);
    let nearest = (route.points.iter()).map(|point| point.at.distance(from));
    assert!(
        nearest.fold(f64::MAX, f64::min) > 1.9,
        "never towards it: {route:?}"
    );
}

#[test]
fn a_search_stops_when_nobody_wants_it_and_never_does_more_than_allowed() {
    let world = World::default();
    let goal = to(40.5, 9.0, 0.5);
    let start = DVec3::new(0.5, 0.0, 0.5);
    assert!(find(&world, &cow(), start, &goal, &LIMITS, || true).is_none());
    let few = Limits {
        places: 100,
        ..LIMITS
    };
    let route = find(&world, &cow(), start, &goal, &few, || false).unwrap();
    assert_eq!((route.searched, route.end), (100, End::Cut));
}

#[test]
fn a_change_across_the_way_is_noticed() {
    let start = DVec3::new(0.5, 0.0, 0.5);
    let route = go(&World::default(), &cow(), start.into(), to(10.5, 0.0, 0.5));
    for (block, y) in [(PathBlock::WALL, 0), (LAVA, 0), (PathBlock::AIR, -1)] {
        let world = World::default().fill([5, y, 0], [5, y, 1], block);
        assert!(
            !route.holds(&world, &cow(), start, 0, 9),
            "{block:?}: {route:?}"
        );
    }
    let beside = World::default().fill([5, 0, 2], [5, 0, 2], PathBlock::WALL);
    assert!(route.holds(&beside, &cow(), start, 0, 9));
}

#[test]
fn a_way_is_joined_where_the_body_is_by_now() {
    let world = World::default().fill([5, 0, -4], [5, 2, 4], PathBlock::WALL);
    let start = DVec3::new(0.5, 0.0, 0.5);
    let route = go(&world, &zombie(), start.to_array(), to(10.5, 0.0, 0.5));
    let second = route.points[0].at.lerp(route.points[1].at, 0.5);
    let left = |feet| Follow::joining(route.clone(), start, feet).map(|way| way.ahead().len());
    let all = route.points.len();
    assert_eq!(left(start), Some(all));
    assert_eq!(left(start + DVec3::NEG_X), Some(all), "just behind");
    assert_eq!(left(second), Some(all - 1), "the first point is behind it");
    assert_eq!(left(start + DVec3::Z * 9.0), None);
}
