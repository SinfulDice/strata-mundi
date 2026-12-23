use super::*;
use std::f32::consts::FRAC_PI_2;
use strata_core::shape::Shape;

const EYES: DVec3 = DVec3::new(0.5, 1.62, 0.5);

fn eyes(yaw_degrees: f32, pitch_degrees: f32) -> Camera {
    Camera::new(EYES, yaw_degrees, pitch_degrees, 70.0)
}

fn floor(_: i32, y: i32, _: i32) -> bool {
    y < 0
}

fn behind(eyes: &Camera, solids: &impl Solids) -> Camera {
    ViewCamera::settled(eyes, (ViewMode::Behind, 4.0), solids)
}

/// No block comes closer to the camera than a little less than the margin.
fn is_free(camera: &Camera, solids: &impl Solids) -> bool {
    let half = MARGIN - 1e-3;
    let around = Aabb {
        min: camera.position - half,
        max: camera.position + half,
    };
    !around.collides(solids)
}

#[test]
fn the_views_follow_each_other_round() {
    let mut mode = ViewMode::First;
    for expected in [ViewMode::Behind, ViewMode::Front, ViewMode::First] {
        mode = mode.next();
        assert_eq!(mode, expected);
    }
}

#[test]
fn in_the_open_the_camera_is_at_its_distance_and_looks_the_right_way() {
    let eyes = eyes(30.0, 0.0);
    let back = behind(&eyes, &floor);
    assert!((back.position.distance(EYES) - 4.0).abs() < 1e-6);
    assert!(back.forward().distance(eyes.forward()) < 1e-5);
    let front = ViewCamera::settled(&eyes, (ViewMode::Front, 4.0), &floor);
    assert!(front.forward().distance(-eyes.forward()) < 1e-5);
    let towards = (EYES - front.position).as_vec3().normalize();
    assert!(towards.distance(front.forward()) < 1e-5);
    assert_eq!(
        ViewCamera::settled(&eyes, (ViewMode::First, 4.0), &floor),
        eyes
    );
}

#[test]
fn a_wall_behind_stops_the_camera_before_it() {
    // Looking north, a wall two blocks to the south.
    let wall = |_: i32, y: i32, z: i32| y < 0 || z >= 2;
    let camera = behind(&eyes(0.0, 0.0), &wall);
    let gap = 2.0 - camera.position.z;
    assert!((MARGIN - 1e-6..0.6).contains(&gap), "{gap}");
    assert!(is_free(&camera, &wall));
}

#[test]
fn a_corner_never_lets_the_camera_through() {
    let corner = |x: i32, y: i32, z: i32| y < 0 || z >= 1 || x >= 1;
    for step in 0..72 {
        for pitch in [-60.0, -20.0, 0.0, 35.0, 80.0] {
            let camera = behind(&eyes(step as f32 * 5.0, pitch), &corner);
            assert!(is_free(&camera, &corner), "{step} {pitch}: {camera:?}");
            assert!(camera.position.x < 1.0 && camera.position.z < 1.0);
        }
    }
}

#[test]
fn slabs_stop_the_camera_only_where_they_are() {
    // Slabs in the upper half of the cells at the height of the eyes, two blocks behind.
    let slab = |upper: bool| {
        move |_: i32, y: i32, z: i32| match (y, z) {
            (..=-1, _) => Shape::Full,
            (1, 2..) if upper => Shape::Octants(0b1111_0000),
            (1, 2..) => Shape::Octants(0b0000_1111),
            _ => Shape::Empty,
        }
    };
    let level = eyes(0.0, 0.0);
    let stopped = behind(&level, &slab(true));
    assert!(stopped.position.z < 2.0 - MARGIN + 1e-6);
    assert!(is_free(&stopped, &slab(true)));
    let mut high = level;
    high.position.y = 1.75;
    let over = behind(&high, &slab(false));
    assert!((over.position.z - 4.5).abs() < 1e-6, "above a low slab");
}

#[test]
fn under_a_low_ceiling_the_camera_stays_below() {
    // Sneaking in a passage one block and a half high, looking down: the camera goes up.
    let low = |_: i32, y: i32, _: i32| match y {
        ..=-1 => Shape::Full,
        1 => Shape::Octants(0b1111_0000),
        _ => Shape::Empty,
    };
    let mut sneaking = eyes(0.0, -40.0);
    sneaking.position.y = 1.38;
    let camera = behind(&sneaking, &low);
    assert!(
        camera.position.y <= 1.5 - MARGIN + 1e-6,
        "{}",
        camera.position.y
    );
    assert!(is_free(&camera, &low));
}

#[test]
fn the_camera_eases_without_trembling_nor_entering_a_wall() {
    let mut view = ViewCamera::default();
    let open = |_: i32, y: i32, _: i32| y < 0;
    let wall = |_: i32, y: i32, z: i32| y < 0 || z >= 3;
    let eyes = eyes(0.0, 0.0);
    let settings = (ViewMode::Behind, 4.0);
    view.place(&eyes, settings, 0.016, &open);
    let mut last = f64::MAX;
    for _ in 0..200 {
        let camera = view.place(&eyes, settings, 0.016, &wall);
        assert!(is_free(&camera, &wall));
        assert!(camera.position.z <= last + 1e-9, "never away again");
        last = camera.position.z;
    }
    let first = view.place(&eyes, settings, 0.016, &open);
    assert!(first.position.z - last < 0.3, "eased back out");
    let mut far = first;
    for _ in 0..300 {
        far = view.place(&eyes, settings, 0.016, &open);
    }
    assert!((far.position.z - 4.5).abs() < 0.01);
}

#[test]
fn straight_up_and_down_stay_finite() {
    for pitch in [-FRAC_PI_2, FRAC_PI_2] {
        let camera = behind(&eyes(0.0, pitch.to_degrees()), &floor);
        assert!(camera.position.is_finite());
        assert!(is_free(&camera, &floor));
    }
}

#[test]
fn a_low_ceiling_lowers_the_camera_without_steps() {
    let ceiling = |_: i32, y: i32, _: i32| !(0..2).contains(&y);
    let mut before: Option<f64> = None;
    for step in 0..=100 {
        let mut eyes = eyes(0.0, 0.0);
        eyes.position.y = 1.62 + f64::from(step) * 0.0025;
        let y = behind(&eyes, &ceiling).position.y;
        assert!(y <= 2.0 - MARGIN + 1e-6);
        assert!(
            before.is_none_or(|before| (y - before).abs() < 0.003),
            "{y}"
        );
        before = Some(y);
    }
}

#[test]
fn the_body_hides_from_a_camera_in_it_and_does_not_flicker() {
    let eyes = eyes(0.0, 0.0);
    let feet = EYES - DVec3::Y * 1.62;
    let at = |offset: DVec3, before| {
        let mut camera = eyes.clone();
        camera.position = EYES + offset;
        body_hides(&camera, &eyes, feet, before)
    };
    assert!(at(DVec3::ZERO, false));
    assert!(!at(DVec3::Z * 0.7, false) && at(DVec3::Z * 0.7, true));
    assert!(!at(DVec3::Z * 0.9, true));
    let legs = DVec3::new(0.0, -1.3, 0.2);
    assert!(at(legs, false), "looking straight up");
    assert!(!at(legs + DVec3::Z, true));
}
