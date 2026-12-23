use super::super::{MovementSettings, step};
use super::*;
use crate::shape::Shape;
use std::f32::consts::{FRAC_PI_2, FRAC_PI_4};

/// Floor under y = 0 except over the pit (x in 2..12), wall at z = -1, and what is
/// climbed.
struct Hall<F>(F);

impl<F: Fn(i32, i32, i32) -> Option<Climb>> Terrain for Hall<F> {
    fn solid(&self, x: i32, y: i32, z: i32) -> bool {
        (y < 0 && !(2..12).contains(&x)) || y < -40 || z == -1
    }

    fn shape(&self, x: i32, y: i32, z: i32) -> Shape {
        self.solid(x, y, z).into()
    }

    fn climb(&self, x: i32, y: i32, z: i32) -> Option<Climb> {
        (self.0)(x, y, z)
    }
}

/// Walks forward (radians: 0 toward the wall, a quarter turn along it, east).
fn walk(start: [f64; 3], yaw: f32, ticks: u32, terrain: &impl Terrain) -> (Body, f64) {
    let input = MoveInput {
        wish: [0.0, 1.0],
        yaw,
        ..MoveInput::default()
    };
    let mut body = Body::at(DVec3::from_array(start));
    let mut top = f64::MIN;
    for _ in 0..ticks {
        step(&mut body, &input, &MovementSettings::default(), terrain);
        top = top.max(body.position.y);
    }
    (body, top)
}

const EAST: f32 = FRAC_PI_2;

fn ladder(x: i32, y: i32, z: i32) -> Option<Climb> {
    (z == 0 && (-9..=-3).contains(&x) && (0..6).contains(&y)).then_some(Climb::Side(Face::North))
}

#[test]
fn walking_past_a_ladder_stays_on_the_ground() {
    let hall = Hall(ladder);
    for yaw in [EAST, EAST - 0.2] {
        let (body, top) = walk([-9.5, 0.0, 0.3], yaw, 30, &hall);
        assert!(body.position.x > -5.0, "went by: {:?}", body.position);
        assert!(top < 0.01, "took off to {top}");
    }
}

#[test]
fn pushing_toward_a_ladder_climbs_it() {
    let hall = Hall(ladder);
    for yaw in [0.0, FRAC_PI_4] {
        let (_, top) = walk([-8.5, 0.0, 0.5], yaw, 20, &hall);
        assert!(top > 1.8, "climbed to {top}");
    }
    let (_, top) = walk([-6.5, 0.0, 0.5], std::f32::consts::PI, 20, &hall);
    assert!(top < 0.01, "walking away: {top}");
}

#[test]
fn a_row_of_open_trapdoors_over_a_pit_is_no_bridge() {
    let row = |_, y, z| (y == 0 && z == 0).then_some(Climb::AboveLadder(Face::North));
    let (body, _) = walk([0.5, 0.0, 0.3], EAST, 60, &Hall(row));
    assert!(body.position.y < -10.0, "crossed: {:?}", body.position);
}

#[test]
fn a_trapdoor_continues_only_the_ladder_under_it_on_its_side() {
    let over = |trapdoor: Face| {
        Hall(move |x, y, z| match (x, y, z) {
            (3, -9..0, 0) => Some(Climb::Side(Face::North)),
            (3, 0, 0) => Some(Climb::AboveLadder(trapdoor)),
            _ => None,
        })
    };
    let (_, top) = walk([3.5, -1.0, 0.3], 0.0, 40, &over(Face::North));
    assert!(top > 0.9, "out of the hole: {top}");
    let (_, other) = walk([3.5, -1.0, 0.3], 0.0, 40, &over(Face::South));
    assert!(other < 0.5, "held by nothing: {other}");
}

#[test]
fn a_rope_is_climbed_against_a_wall_and_walked_through_elsewhere() {
    let rope = |z| Hall(move |x, y, at| (x == -5 && at == z && y < 9).then_some(Climb::Rope));
    let (_, top) = walk([-4.5, 0.0, 0.5], 0.0, 30, &rope(0));
    assert!(top > 2.0, "climbed to {top}");
    let (body, top) = walk([-6.5, 0.0, 5.5], EAST, 30, &rope(5));
    assert!(body.position.x > -3.0 && top < 0.01, "{:?}", body.position);
}
