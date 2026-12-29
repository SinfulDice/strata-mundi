use super::super::TerrainFns;
use super::*;
use crate::content::LiquidMotion;
use crate::physics::{Climb, LiquidCell};

fn handling() -> Handling {
    Handling {
        stature: Stature {
            width: 1.4,
            height: 1.6,
            eyes: 1.5,
        },
        seat: 0.9,
        speed: 10.0,
        trot: 0.5,
        aside: 0.3,
        swim: 3.0,
        jump: 2.0,
        charge: 20,
        step: 1.0,
        turn: 0.3,
        grip: 0.4,
        gravity: 32.0,
        floats: true,
    }
}

fn on_floor() -> Ride {
    let mut ride = Ride {
        body: Body::at(DVec3::new(0.5, 0.0, 0.5)),
        yaw: 0.0,
        charge: 0,
    };
    run(&mut ride, MoveInput::default(), 3, &floor);
    ride
}

fn floor(_: i32, y: i32, _: i32) -> bool {
    y < 0
}

fn forward(sprint: bool) -> MoveInput {
    MoveInput {
        wish: [0.0, 1.0],
        sprint,
        ..MoveInput::default()
    }
}

fn run(ride: &mut Ride, input: MoveInput, ticks: usize, terrain: &impl Terrain) -> f64 {
    let mut highest = ride.body.position.y;
    for _ in 0..ticks {
        step_ride(ride, &input, &handling(), terrain);
        highest = highest.max(ride.body.position.y);
    }
    highest
}

/// A rope in the column of the mount, over the floor.
struct Shaft;

impl Terrain for Shaft {
    fn solid(&self, x: i32, y: i32, z: i32) -> bool {
        floor(x, y, z)
    }

    fn climb(&self, x: i32, y: i32, z: i32) -> Option<Climb> {
        (x == 0 && z == 0 && y >= 0).then_some(Climb::Rope)
    }
}

#[test]
fn a_mount_climbs_no_rope() {
    let mut ride = on_floor();
    ride.body.position.y = 6.0;
    let high = run(&mut ride, forward(false), 40, &Shaft);
    assert!(high <= 6.0 && ride.body.position.y < 1e-6);
}

#[test]
fn it_trots_gallops_and_goes_slowly_backwards() {
    let speed = |input| {
        let mut ride = on_floor();
        run(&mut ride, input, 40, &floor);
        ride.body.velocity.with_y(0.0).length()
    };
    assert!((speed(forward(false)) - 5.0).abs() < 0.05);
    assert!((speed(forward(true)) - 10.0).abs() < 0.05);
    let back = MoveInput {
        wish: [0.0, -1.0],
        ..MoveInput::default()
    };
    assert!((speed(back) - 1.5).abs() < 0.05);
}

#[test]
fn a_jump_held_longer_goes_higher_and_leaves_when_let_go() {
    let jump = MoveInput {
        jump: true,
        ..MoveInput::default()
    };
    let mut before = 0.0;
    for held in [1, 10, 20, 60] {
        let mut ride = on_floor();
        assert_eq!(run(&mut ride, jump, held, &floor), 0.0, "still charging");
        let top = run(&mut ride, MoveInput::default(), 30, &floor);
        let wanted = handling().jump_height(held.min(20) as u8);
        assert!((top - wanted).abs() < 0.05, "{held}: {top} for {wanted}");
        assert!(top >= before);
        before = top;
    }
    assert!((before - 2.0).abs() < 0.05);
}

#[test]
fn it_turns_little_by_little_to_where_the_rider_looks() {
    let mut ride = on_floor();
    let look = MoveInput {
        yaw: 1.0,
        ..MoveInput::default()
    };
    run(&mut ride, look, 1, &floor);
    assert!((ride.yaw - 0.3).abs() < 1e-6);
    run(&mut ride, look, 9, &floor);
    assert!((ride.yaw - 1.0).abs() < 1e-6);
}

#[test]
fn it_climbs_one_block_and_stops_where_its_rider_would_not_fit() {
    let step = |_: i32, y: i32, z: i32| y < 0 || y == 0 && z < -3;
    let mut ride = on_floor();
    run(&mut ride, forward(false), 40, &step);
    assert!(ride.body.position.y == 1.0 && ride.body.position.z < -4.0);
    let low = |_: i32, y: i32, z: i32| y < 0 || y >= 2 && z < -3;
    let mut ride = on_floor();
    run(&mut ride, forward(true), 40, &low);
    assert!(
        ride.body.position.z > -3.0 + 0.69,
        "a passage two blocks high"
    );
}

#[test]
fn it_swims_with_its_rider_above_the_water() {
    let sea = TerrainFns {
        solid: |_: i32, y: i32, _: i32| y < -20,
        liquid: |_: i32, y: i32, _: i32| {
            (y < 0).then_some(LiquidCell {
                motion: LiquidMotion::default(),
                surface: 1.0,
            })
        },
        climb: |_: i32, _: i32, _: i32| None,
    };
    let mut ride = on_floor();
    run(&mut ride, forward(false), 200, &sea);
    let eyes = ride.seat(&handling()).y + super::super::EYE_HEIGHT;
    assert!(eyes > 0.5, "the rider breathes: {eyes}");
    assert!(ride.body.position.z < -5.0);
}
