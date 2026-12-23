use super::*;
use glam::Vec2;
use std::f32::consts::FRAC_PI_2;

#[test]
fn bones_are_sorted_and_children_follow_their_parent() {
    let mut rig = rig();
    let names: Vec<_> = rig.bones.iter().map(|b| b.name.as_str()).collect();
    assert_eq!(names, ["body", "other", "arm", "hand"]);
    let mut rest = Vec::new();
    rig.rest_pose(&mut rest);
    assert_eq!(rest, vec![Affine3A::IDENTITY; 4]);
    let (arm, hand) = (rig.bone("arm").unwrap(), rig.bone("hand").unwrap());
    rig.bones[arm].rest = build::turn(Vec3::new(0.0, FRAC_PI_2, 0.0));
    let mut turned = Vec::new();
    rig.rest_pose(&mut turned);
    // A quarter turn right sends the right side backwards.
    let tip = turned[hand].transform_point3(Vec3::new(0.5, 0.0, 0.0));
    assert!(tip.abs_diff_eq(Vec3::new(0.0, 0.0, 0.5), 1e-5), "{tip}");
    let held = rig.attached(AttachPoint::MainHand, &turned).unwrap();
    let held = Vec3::from(held.translation);
    assert!(
        held.abs_diff_eq(Vec3::new(0.0, 0.0, 6.0 / 16.0), 1e-5),
        "{held}"
    );
    assert!(rig.attached(AttachPoint::Back, &turned).is_none());
}

#[test]
fn angles_turn_the_way_the_packs_are_told() {
    let turned = |p, y, r, v: Vec3| build::turn(Vec3::new(p, y, r)) * v;
    let near = |a: Vec3, b: Vec3| assert!(a.abs_diff_eq(b, 1e-5), "{a} {b}");
    near(turned(FRAC_PI_2, 0.0, 0.0, Vec3::NEG_Z), Vec3::Y);
    near(turned(FRAC_PI_2, 0.0, 0.0, Vec3::NEG_Y), Vec3::NEG_Z);
    near(turned(0.0, FRAC_PI_2, 0.0, Vec3::NEG_Z), Vec3::X);
    near(turned(0.0, 0.0, FRAC_PI_2, Vec3::Y), Vec3::X);
}

#[test]
fn wrong_rigs_say_what_is_wrong() {
    let cases = [
        (
            r#"parent: "arm""#,
            r#"parent: "leg""#,
            "unknown parent `leg`",
        ),
        (
            r#"(name: "body","#,
            r#"(name: "body", parent: "hand","#,
            "parent loop: `hand`, `arm`, `body`",
        ),
        (
            r#"name: "other""#,
            r#"name: "arm""#,
            "two bones are named `arm`",
        ),
        (
            "uv: (0, 8)",
            "uv: (25, 8)",
            "bone `hand`: the 2×2×2 cube at uv (25, 8) leaves the 32×32",
        ),
        ("uv: (0, 8)", "uv: (0, 4294967295)", "leaves the 32×32"),
        (
            r#"bone: "hand""#,
            r#"bone: "paw""#,
            "attachment MainHand is on an unknown bone `paw`",
        ),
        ("MainHand", "Paw", "Paw"),
        (
            "at: (6, 0, 0))",
            "at: (6, 0, 0)), (point: MainHand, bone: \"arm\", at: (0, 0, 0))",
            "two attachments for MainHand",
        ),
        ("pivot: (4, 0, 0)", "pivot: (4000, 0, 0)", "blocks away"),
        (
            "size: (2, 2, 2)",
            "size: (2, 0, 0)",
            "flat on one side only",
        ),
        ("(32, 32)", "(32, 4)", "32×4"),
        (r#"["hand"]"#, r#"["hend"]"#, "moves no role `hend`"),
        ("phase: 0.5", "phase: NaN", "`phase` and `gain`"),
        ("pivot: (4, 0, 0), ", "", "bone `hand`: no `pivot`"),
        (
            r#"skin: "t:skin""#,
            r#"skin: "t:skin", density: 0"#,
            "`density`",
        ),
    ];
    for (from, to, message) in cases {
        assert!(RIG.contains(from), "{from}");
        let error = make(&RIG.replacen(from, to, 1), MOVE).unwrap_err();
        assert!(error.contains(message), "{to}: {error}");
    }
    let none = RIG.split("bones:").next().unwrap().to_owned() + "bones: [])";
    assert!(make(&none, MOVE).unwrap_err().contains("1 to 64 bones"));
}

#[test]
fn wrong_animations_say_what_is_wrong() {
    let cases = [
        ("run_speed: 4", "run_speed: 1", "`walk_speed` < `run_speed`"),
        ("blend: 0.2", "blend: 0", "`blend`"),
        ("length: 1.5", "length: 0", "`walk`: `length`"),
        (
            "death: (length: 1,",
            "death: (length: 6,",
            "`death`: `length`",
        ),
        ("amplitude: 30", "amplitude: 1e9", "`walk`: track of `arm`"),
        ("max_yaw: 60", "max_yaw: 600", "look of `hand`"),
    ];
    for (from, to, message) in cases {
        let error = make(RIG, &MOVE.replacen(from, to, 1)).unwrap_err();
        assert!(error.contains(message), "{to}: {error}");
    }
}

#[test]
fn a_density_of_32_pixels_halves_the_model() {
    let fine = make(
        &RIG.replace("skin: \"t:skin\"", "skin: \"t:skin\", density: 32"),
        MOVE,
    );
    let (coarse, fine) = (rig(), fine.unwrap());
    assert_eq!(fine.cubes[0].max * 2.0, coarse.cubes[0].max);
    assert_eq!(fine.cubes[0].uv, coarse.cubes[0].uv);
}

#[test]
fn faces_look_outwards_with_their_part_of_the_skin() {
    let rig = rig();
    assert_eq!(rig.quads().count(), 12);
    for quad in rig.quads() {
        let [a, b, c, _] = quad.corners.map(|(at, _)| at);
        let outside = (b - a).cross(c - b).normalize();
        assert!(outside.abs_diff_eq(quad.normal, 1e-5));
    }
    // The front of the body: its left edge is the creature's right side.
    let front = rig.quads().find(|q| q.normal == Vec3::NEG_Z).unwrap();
    let (at, uv) = front.corners[0];
    assert_eq!(at, Vec3::new(2.0, 4.0, -2.0) / 16.0);
    assert_eq!(uv, Vec2::new(4.0, 4.0) / 32.0);
    let flipped = RIG.replace("uv: (0, 0)", "uv: (0, 0), mirror: true, inflate: 1");
    let flipped = make(&flipped, MOVE).unwrap();
    let front = flipped.quads().find(|q| q.normal == Vec3::NEG_Z).unwrap();
    let (at, uv) = front.corners[0];
    assert_eq!(at, Vec3::new(3.0, 5.0, -3.0) / 16.0);
    assert_eq!(uv, Vec2::new(8.0, 4.0) / 32.0);
    let flat = RIG.replace("size: (4, 4, 4)", "size: (4, 4, 0)");
    assert_eq!(make(&flat, MOVE).unwrap().quads().count(), 8);
}

const ARMOUR: &str = r#"Rig(
    skin: "t:armour", texture_size: (16, 16), over: "t:rig", bones: [
        (name: "hand", cubes: [(from: (4, -1, -1), size: (2, 2, 2), uv: (0, 0), inflate: 1)]),
        (name: "body", parent: None, pivot: (0, 0, 0), cubes: [
            (from: (-2, 0, -2), size: (1, 1, 1), uv: (0, 4)),
        ]),
    ],
)"#;

#[test]
fn a_rig_worn_over_another_takes_its_bones() {
    let base = rig();
    let worn = build::build_over(&parse(ARMOUR).unwrap(), &base).unwrap();
    assert_eq!(worn.bones, base.bones);
    let bones = worn
        .cubes
        .iter()
        .map(|cube| base.bones[cube.bone].name.as_str());
    assert_eq!(bones.collect::<Vec<_>>(), ["hand", "body"]);
    let mut state = AnimationState::new(0);
    state.advance(&base.motion, &walking(1.0), 0.2);
    assert_eq!(pose(&worn, &state), pose(&base, &state));
}

#[test]
fn a_rig_that_does_not_fit_what_it_is_over_says_why() {
    let cases = [
        (
            r#"name: "hand""#,
            r#"name: "paw""#,
            "bone `paw`: not in the rig",
        ),
        (
            r#"name: "hand""#,
            r#"name: "hand", parent: "body""#,
            "`parent`",
        ),
        (
            r#"name: "hand""#,
            r#"name: "hand", pivot: (4, 1, 0)"#,
            "`pivot`",
        ),
        (
            r#"name: "hand""#,
            r#"name: "hand", rotation: (9, 0, 0)"#,
            "`rotation`",
        ),
        (
            r#"name: "hand""#,
            r#"name: "hand", roles: ["arm"]"#,
            "no `roles`",
        ),
        (r#"name: "hand""#, r#"name: "body""#, "written twice"),
    ];
    for (from, to, message) in cases {
        let def = parse(&ARMOUR.replacen(from, to, 1)).unwrap();
        let error = build::build_over(&def, &rig()).unwrap_err();
        assert!(error.contains(message), "{to}: {error}");
    }
}
