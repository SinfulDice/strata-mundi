use super::*;
use crate::content::LiquidMotion;
use crate::physics::{
    Body, LiquidCell, MoveInput, MovementSettings, Terrain, TerrainFns, step, step_with,
};
use glam::DVec3;

/// A canal, its surface in the cells at y = 1: still for x < 0, flowing east down to
/// x = 7, where a wall ends it.
struct Canal {
    floor: i32,
}

impl Terrain for Canal {
    fn solid(&self, x: i32, y: i32, z: i32) -> bool {
        y < self.floor || !(-8..=7).contains(&x) || z != 0
    }

    fn liquid(&self, x: i32, y: i32, z: i32) -> Option<LiquidCell> {
        let surface = if y == 0 {
            1.0
        } else {
            0.875 - 0.1 * f64::from(x.max(0))
        };
        ((0..=1).contains(&y) && !self.solid(x, y, z)).then_some(LiquidCell {
            motion: LiquidMotion {
                current: 1.6,
                ..LiquidMotion::default()
            },
            surface,
        })
    }
}

const FISH: Gait = Gait {
    swim: 3.0,
    lift: 3.0,
    aquatic: true,
    ..Gait::PLAYER
};

fn small(x: f64, y: f64) -> Body {
    let stature = Stature {
        width: 0.4,
        height: 0.4,
        eyes: 0.2,
    };
    Body::of(stature, DVec3::new(x, y, 0.5))
}

fn swim(body: &mut Body, input: MoveInput, ticks: u32) {
    let settings = MovementSettings::default();
    for _ in 0..ticks {
        step_with(body, &input, &settings, &FISH, &Canal { floor: 0 });
    }
}

#[test]
fn an_aquatic_body_stays_where_it_is_in_still_water_and_goes_up_and_down() {
    let mut fish = small(-4.5, 0.8);
    swim(&mut fish, MoveInput::default(), 100);
    assert!(
        fish.position.distance(DVec3::new(-4.5, 0.8, 0.5)) < 1e-9,
        "it neither sinks nor rises"
    );
    let up = MoveInput {
        jump: true,
        ..MoveInput::default()
    };
    swim(&mut fish, up, 100);
    let top = fish.aabb().max.y;
    assert!((1.7..2.1).contains(&top), "under the surface: {top}");
    let down = MoveInput {
        sneak: true,
        ..MoveInput::default()
    };
    swim(&mut fish, down, 100);
    assert!(fish.position.y < 0.01 && fish.on_ground);
}

#[test]
fn a_current_carries_whoever_does_not_swim_against_it() {
    let settings = MovementSettings::default();
    let drifted = |x: f64, input: MoveInput| {
        let mut body = Body::at(DVec3::new(x, 1.0, 0.5));
        for _ in 0..40 {
            step(&mut body, &input, &settings, &Canal { floor: 1 });
        }
        body.position.x - x
    };
    let still = MoveInput::default();
    assert_eq!(drifted(-6.5, still), 0.0);
    let carried = drifted(1.5, still);
    assert!((0.5..3.0).contains(&carried), "carried by {carried}");
    let against = MoveInput {
        wish: [0.0, 1.0],
        yaw: -std::f32::consts::FRAC_PI_2,
        ..MoveInput::default()
    };
    assert!(drifted(4.5, against) < -0.3, "one can swim up a stream");
}

#[test]
fn a_wide_body_needs_a_wide_way() {
    let way = |x: i32, y: i32, _: i32| y < 0 || x != 0;
    let settings = MovementSettings::default();
    let north = MoveInput {
        wish: [0.0, 1.0],
        yaw: std::f32::consts::FRAC_PI_2,
        ..MoveInput::default()
    };
    for (width, room) in [(0.6, 0.2), (0.9, 0.05)] {
        let stature = Stature {
            width,
            ..Stature::PLAYER
        };
        let mut body = Body::of(stature, DVec3::new(0.5, 0.0, 0.5));
        for _ in 0..20 {
            step_with(&mut body, &north, &settings, &Gait::PLAYER, &way);
        }
        assert!((body.position.x - 0.5 - room).abs() < 1e-6, "{width}");
    }
}

#[test]
fn pushed_against_the_end_of_a_stream_it_does_not_climb_by_itself() {
    // The wall at x = 8 is as high as the bank: one block above the floor of the canal.
    let bank = |x: i32, y: i32, z: i32| z != 0 || y < 1 || (x >= 8 && y < 2);
    let liquid = |x: i32, y: i32, z: i32| Canal { floor: 1 }.liquid(x, y, z);
    let world = TerrainFns {
        solid: bank,
        liquid,
        climb: |_: i32, _: i32, _: i32| None,
    };
    let settings = MovementSettings::default();
    for gait in [
        Gait::PLAYER,
        Gait {
            careful: false,
            ..Gait::PLAYER
        },
    ] {
        // Sinking along the bank, its top within reach.
        let mut body = Body::at(DVec3::new(7.5, 1.5, 0.5));
        let mut run = |input: MoveInput, ticks: u32| {
            let mut highest = f64::MIN;
            for _ in 0..ticks {
                step_with(&mut body, &input, &settings, &gait, &world);
                highest = highest.max(body.position.y);
            }
            (body.position, highest)
        };
        let (_, highest) = run(MoveInput::default(), 60);
        assert!(highest <= 1.5, "nobody asked to climb: {highest}");
        let (at, highest) = run(MoveInput::default(), 100);
        assert!(at.x > 7.5 && highest < 1.01, "{at} up to {highest}");
    }
}

#[test]
fn a_ledge_under_water_does_not_hold_a_diver() {
    let ledge = |x: i32, y: i32, _: i32| y < 0 || (x < 0 && y < 4);
    let motion = LiquidMotion {
        current: 0.0,
        ..LiquidMotion::default()
    };
    let liquid = |_: i32, y: i32, _: i32| {
        (y < 9).then_some(LiquidCell {
            motion,
            surface: 1.0,
        })
    };
    let world = TerrainFns {
        solid: ledge,
        liquid,
        climb: |_: i32, _: i32, _: i32| None,
    };
    let down_east = MoveInput {
        wish: [0.0, 1.0],
        yaw: std::f32::consts::FRAC_PI_2,
        sneak: true,
        ..MoveInput::default()
    };
    let walker = Gait {
        careful: false,
        ..Gait::PLAYER
    };
    let diver = Gait {
        careful: false,
        ..FISH
    };
    let end = |gait: Gait| {
        let mut body = small(-0.5, 4.0);
        for _ in 0..200 {
            step_with(
                &mut body,
                &down_east,
                &MovementSettings::default(),
                &gait,
                &world,
            );
        }
        body.position
    };
    for gait in [diver, walker] {
        let at = end(gait);
        assert!(at.x > 1.0 && at.y < 0.01, "{at}");
    }
    assert!(end(Gait::PLAYER).x < 0.3, "the player holds on to the edge");
}

#[test]
fn a_wild_velocity_neither_freezes_nor_loses_a_body() {
    let ground = |_: i32, y: i32, _: i32| y < 0;
    for speed in [1e300, f64::INFINITY, f64::NAN] {
        let mut body = small(0.5, 0.0);
        body.velocity = DVec3::new(speed, -speed, 0.0);
        step(
            &mut body,
            &MoveInput::default(),
            &MovementSettings::default(),
            &ground,
        );
        assert!(body.position.length() < 20.0, "{}", body.position);
        assert!(body.velocity.is_finite());
    }
}
