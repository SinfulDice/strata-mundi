use super::*;
use glam::Vec2;
use std::f32::consts::{FRAC_PI_2, PI};

const RIG: &str = r#"Rig(
    skin: "t:skin", texture_size: (32, 32), animation: "t:move",
    bones: [
        (name: "hand", parent: "arm", pivot: (4, 0, 0), roles: ["hand"], cubes: [
            (from: (4, -1, -1), size: (2, 2, 2), uv: (0, 8)),
        ]),
        (name: "arm", parent: "body", pivot: (0, 0, 0), roles: ["arm"]),
        (name: "body", pivot: (0, 0, 0), cubes: [(from: (-2, 0, -2), size: (4, 4, 4), uv: (0, 0))]),
        (name: "other", parent: "body", pivot: (0, 0, 0), roles: ["arm"], phase: 0.5, mirror: true),
    ],
    attachments: [(point: MainHand, bone: "hand", at: (6, 0, 0))],
)"#;

const MOVE: &str = r#"Animation(
    walk_speed: 1, run_speed: 4, blend: 0.2,
    look: [(role: "hand", max_pitch: 30, max_yaw: 60)],
    idle: (length: 2, tracks: [(role: "arm", channel: Yaw, amplitude: 5, fine: true)]),
    walk: (length: 1.5, tracks: [(role: "arm", channel: Pitch, amplitude: 30)]),
    run: (length: 3, tracks: [(role: "arm", channel: Pitch, amplitude: 60), (role: "arm", channel: Y, amplitude: 2, wave: Bounce)]),
    air: (tracks: [(role: "arm", channel: Roll, center: 40)]),
    rest: (tracks: [(role: "arm", channel: Y, center: -4)]),
    attack: (length: 0.5, tracks: [(role: "hand", channel: Pitch, center: -80)]),
    hurt: (length: 0.4, tracks: [(role: "hand", channel: Roll, amplitude: 10)]),
    death: (length: 1, tracks: [(role: "arm", channel: Yaw, center: 90)]),
)"#;

fn parse<T: serde::de::DeserializeOwned>(text: &str) -> Result<T, String> {
    ron::Options::default()
        .with_default_extension(ron::extensions::Extensions::IMPLICIT_SOME)
        .from_str(text)
        .map_err(|e| e.to_string())
}

fn make(rig: &str, animation: &str) -> Result<Rig, String> {
    let def: RigDef = parse(rig)?;
    let animation: AnimationDef = parse(animation)?;
    animation.validate()?;
    let mut rig = build::build(&def)?;
    rig.motion = Motion::bind(&animation, &def, &rig.bones)?;
    rig.measure();
    Ok(rig)
}

fn rig() -> Rig {
    make(RIG, MOVE).unwrap()
}

fn walking(speed: f32) -> AnimationInput {
    AnimationInput {
        speed,
        ..Default::default()
    }
}

fn pose(rig: &Rig, state: &AnimationState) -> Vec<Affine3A> {
    let mut out = Vec::new();
    rig.pose(state, 1.0, &mut out);
    out
}

/// Every corner of the model in `pose`.
fn corners(rig: &Rig, pose: &[Affine3A]) -> Vec<Vec3> {
    let place = |quad: RigQuad| {
        quad.corners
            .map(|(at, _)| pose[quad.bone].transform_point3(at))
    };
    rig.quads().flat_map(place).collect()
}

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

/// Plays a life with sudden changes: `step` gets the moves of every frame.
fn play_a_life(rig: &Rig, dt: f32, mut step: impl FnMut(f32, &AnimationState)) {
    let mut state = AnimationState::new(7);
    let mut hits = 0;
    for frame in 0..(9.0 / dt) as u32 {
        let time = frame as f32 * dt;
        let input = AnimationInput {
            speed: match time {
                1.0..2.0 => 1.0,
                2.0..3.5 => 5.0,
                3.5..4.0 => -1.0,
                _ => 0.0,
            },
            look_yaw: if time % 1.0 < 0.5 { 3.0 } else { -3.0 },
            look_pitch: (time * 3.0).sin() * 2.0,
            stance: match time {
                2.7..3.2 => Stance::Air,
                4.5..5.5 => Stance::Rest,
                5.5..5.8 => Stance::Climb,
                6.0..6.6 => Stance::Swim,
                _ => Stance::Ground,
            },
            rise: 1.5,
            sneaking: (1.5..2.5).contains(&time),
            working: (0.5..0.8).contains(&time) || (6.4..7.0).contains(&time),
            consuming: (3.0..4.0).contains(&time),
            dead: time > 7.5,
        };
        // Attacks started before the end of the last one, at irregular times.
        if time > hits as f32 * 0.31 {
            hits += 1;
            state.attack();
            if hits % 2 == 0 {
                state.hurt();
                state.swap();
            }
        }
        state.advance(&rig.motion, &input, dt);
        step(time, &state);
    }
}

#[test]
fn a_pose_never_jumps() {
    let rig = rig();
    let dt = 1.0 / 1000.0;
    let mut last: Option<Vec<Vec3>> = None;
    let mut moved = 0.0_f32;
    play_a_life(&rig, dt, |time, state| {
        let now = corners(&rig, &pose(&rig, state));
        if let Some(last) = &last {
            for (a, b) in last.iter().zip(&now) {
                let speed = a.distance(*b) / dt;
                moved = moved.max(speed);
                assert!(speed < 12.0, "{speed} blocks per second at {time} s");
            }
        }
        last = Some(now);
    });
    assert!(moved > 0.5, "nothing moved");
}

#[test]
fn movements_stay_within_the_amplitudes() {
    let rig = rig();
    let (arm, hand) = (rig.bone("arm").unwrap(), rig.bone("hand").unwrap());
    play_a_life(&rig, 0.01, |_, state| {
        let moves = rig.moves(state, 1.0);
        let arm = moves[arm];
        assert!(arm.angles.x.abs() <= 60.01_f32.to_radians());
        assert!(arm.angles.y.abs() <= 90.01_f32.to_radians());
        assert!(arm.angles.z.abs() <= 40.01_f32.to_radians());
        assert!((-4.001 / 16.0..=2.001 / 16.0).contains(&arm.slide.y));
        let hand = moves[hand].angles;
        // Look, attack fading under the next one.
        assert!(hand.x.abs() <= (30.0 + 160.01_f32).to_radians());
        assert!(hand.y.abs() <= 60.01_f32.to_radians());
    });
}

/// The rigs of the base pack.
fn packed() -> Vec<Rig> {
    let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../assets/packs");
    let packs = PackSet::discover(&dir, &mut Vec::new());
    let content = crate::content::Content::load(&packs, &PackSet::default()).0;
    content.rigs.iter().map(|(_, _, rig)| rig.clone()).collect()
}

#[test]
fn the_reach_holds_every_pose_and_fits_the_living() {
    let packed = packed();
    assert!(packed.len() >= 2);
    for rig in packed.iter().chain([&rig()]) {
        let [alive, dying] = [false, true].map(|dying| rig.reach(dying));
        play_a_life(rig, 0.01, |time, state| {
            // The dead of `play_a_life` start at 7.5 s.
            let reach = if time > 7.5 { dying } else { alive };
            for corner in corners(rig, &pose(rig, state)) {
                assert!(corner.x.hypot(corner.z) <= reach.radius + 1e-4, "{time}");
                assert!(corner.y >= reach.bottom - 1e-4, "{time}: {corner}");
                assert!(corner.y <= reach.top + 1e-4, "{time}: {corner}");
            }
        });
    }
    for rig in &packed {
        let mut rest = Vec::new();
        rig.rest_pose(&mut rest);
        let still = corners(rig, &rest);
        let wide = still.iter().map(|c| c.x.hypot(c.z)).fold(0.0, f32::max);
        let alive = rig.reach(false);
        // The player's is the widest: a swimmer lies down, arms ahead.
        assert!(alive.radius < wide + 1.8, "{alive:?} for {wide} at rest");
    }
}

#[test]
fn legs_follow_the_ground_covered() {
    let rig = rig();
    let arm = rig.bone("arm").unwrap();
    // Zero crossings of the swing over 6 blocks at walking speed: 1.5 blocks per cycle.
    let mut state = AnimationState::new(0);
    for _ in 0..100 {
        state.advance(&rig.motion, &walking(1.0), 0.02);
    }
    let (mut crossings, mut last) = (0, rig.moves(&state, 1.0)[arm].angles.x);
    for _ in 0..600 {
        state.advance(&rig.motion, &walking(1.0), 0.01);
        let now = rig.moves(&state, 1.0)[arm].angles.x;
        crossings += u32::from(now * last < 0.0);
        last = now;
    }
    assert!((7..=9).contains(&crossings), "{crossings}");
    let other = rig.moves(&state, 1.0)[rig.bone("other").unwrap()].angles.x;
    assert!((other + last).abs() < 1e-3, "half a cycle apart");
}

#[test]
fn a_mirrored_bone_reflects_the_other() {
    let rig = rig();
    let mut state = AnimationState::new(0);
    let flying = AnimationInput {
        stance: Stance::Air,
        ..Default::default()
    };
    for _ in 0..100 {
        state.advance(&rig.motion, &flying, 0.02);
    }
    let moves = rig.moves(&state, 1.0);
    let [right, left] = ["arm", "other"].map(|n| moves[rig.bone(n).unwrap()].angles);
    assert!((right.z - 40_f32.to_radians()).abs() < 1e-4);
    assert_eq!(right.z, -left.z);
}

#[test]
fn far_creatures_drop_the_details() {
    let rig = rig();
    let mut state = AnimationState::new(5);
    let looking = AnimationInput {
        look_yaw: 1.0,
        ..walking(0.0)
    };
    for _ in 0..50 {
        state.advance(&rig.motion, &looking, 0.05);
    }
    let (near, half, far) = (
        rig.moves(&state, 1.0),
        rig.moves(&state, 0.5),
        rig.moves(&state, 0.0),
    );
    let [arm, hand] = ["arm", "hand"].map(|name| rig.bone(name).unwrap());
    assert!(far.iter().all(|m| *m == pose::BoneMove::default()));
    for bone in [arm, hand] {
        assert!(near[bone].angles.y.abs() > 1e-4);
        assert!((half[bone].angles.y * 2.0 - near[bone].angles.y).abs() < 1e-5);
    }
}

#[test]
fn the_same_life_gives_the_same_poses() {
    let rig = rig();
    let record = || {
        let mut poses = Vec::new();
        play_a_life(&rig, 0.02, |_, state| rig.pose(state, 1.0, &mut poses));
        poses
    };
    assert_eq!(record(), record());
}

#[test]
fn absurd_input_does_not_break_a_state() {
    let rig = rig();
    let mut state = AnimationState::new(u32::MAX);
    let absurd = AnimationInput {
        speed: f32::INFINITY,
        look_yaw: f32::NAN,
        look_pitch: f32::NEG_INFINITY,
        ..Default::default()
    };
    for seconds in [f32::NAN, -5.0, 1e30, 0.0, 0.1] {
        state.advance(&rig.motion, &absurd, seconds);
        assert!(pose(&rig, &state).iter().all(|m| m.is_finite()));
    }
    // Without any animation: still, whatever is asked.
    let mut still = rig.clone();
    still.motion = Motion::default();
    state.attack();
    state.advance(&still.motion, &walking(3.0), 0.1);
    assert_eq!(pose(&still, &state), vec![Affine3A::IDENTITY; 4]);
}

#[test]
fn looking_behind_turns_no_farther_than_the_neck() {
    let rig = rig();
    let hand = rig.bone("hand").unwrap();
    let mut state = AnimationState::new(0);
    let behind = AnimationInput {
        look_yaw: PI - 0.1 + 4.0 * PI,
        ..Default::default()
    };
    for _ in 0..100 {
        state.advance(&rig.motion, &behind, 0.05);
    }
    let yaw = rig.moves(&state, 1.0)[hand].angles.y;
    assert!((yaw - 60_f32.to_radians()).abs() < 1e-4);
}

/// Bodies the pack describes with the same pieces: no code knows any species.
#[test]
fn spiders_birds_and_fish_need_no_code() {
    let animation = r#"Animation(walk_speed: 1, run_speed: 3,
        idle: (length: 2, tracks: [(role: "fin", channel: Yaw, amplitude: 8)]),
        walk: (tracks: [
            (role: "leg", channel: Yaw, amplitude: 25),
            (role: "leg", channel: Roll, center: -5, amplitude: 10, phase: 0.25, wave: Bounce),
            (role: "fin", channel: Yaw, amplitude: 20),
        ]),
        air: (length: 0.3, tracks: [(role: "wing", channel: Roll, center: -20, amplitude: 60)]),
    )"#;
    let limb = |name: &str, role: &str, more: &str| {
        format!(r#"(name: "{name}", pivot: (0, 4, 0), roles: ["{role}"], {more}),"#)
    };
    let mut bones = String::new();
    for leg in 0..8 {
        let more = format!("phase: {}, mirror: {}", leg as f32 * 0.25, leg >= 4);
        bones += &limb(&format!("leg_{leg}"), "leg", &more);
    }
    bones += &limb("right_wing", "wing", "");
    bones += &limb("left_wing", "wing", "mirror: true");
    bones += &limb("tail", "fin", "gain: 0.5");
    bones += &limb(
        "tail_tip",
        "fin",
        r#"parent: "tail", gain: 1.5, phase: -0.2"#,
    );
    let head = RIG.split("bones:").next().unwrap();
    let rig = make(&format!("{head} bones: [{bones}])"), animation).unwrap();
    let mut state = AnimationState::new(0);
    let angles =
        |state: &AnimationState, name: &str| rig.moves(state, 1.0)[rig.bone(name).unwrap()].angles;
    let mut widest = [0.0_f32; 2];
    for _ in 0..300 {
        state.advance(&rig.motion, &walking(1.0), 0.01);
        let (first, across) = (angles(&state, "leg_0"), angles(&state, "leg_4"));
        assert!(
            (first + across).abs().max_element() < 1e-4,
            "reflected legs"
        );
        for (widest, bone) in widest.iter_mut().zip(["tail", "tail_tip"]) {
            *widest = widest.max(angles(&state, bone).y);
        }
    }
    assert!(
        widest[1] > widest[0] * 2.5,
        "the tip swings more: {widest:?}"
    );
    let flying = AnimationInput {
        stance: Stance::Air,
        ..walking(0.0)
    };
    for _ in 0..50 {
        state.advance(&rig.motion, &flying, 0.02);
    }
    let [right, left] = ["right_wing", "left_wing"].map(|wing| angles(&state, wing).z);
    assert!(right != 0.0 && right == -left);
}

#[test]
fn layers_add_to_the_walk_and_swimming_falls_back_on_flying() {
    let more = MOVE.replace(
        "death:",
        "sneak: (tracks: [(role: \"arm\", channel: Roll, center: 15)]), climb: (length: 2, \
         tracks: [(role: \"hand\", channel: Pitch, amplitude: 20)]), death:",
    );
    let rig = make(RIG, &more).unwrap();
    let [arm, hand] = ["arm", "hand"].map(|name| rig.bone(name).unwrap());
    let settle = |input: AnimationInput, seconds: f32| {
        let mut state = AnimationState::new(0);
        for _ in 0..(seconds / 0.01) as u32 {
            state.advance(&rig.motion, &input, 0.01);
        }
        rig.moves(&state, 1.0)
    };
    let roll = |moves: &pose::Moves| moves[arm].angles.z.to_degrees();
    let sneaking = AnimationInput {
        sneaking: true,
        ..walking(1.0)
    };
    let sneaked = settle(sneaking, 1.3);
    assert!((roll(&sneaked) - 15.0).abs() < 1e-3);
    let walked = settle(walking(1.0), 1.3)[arm].angles.x;
    assert!(walked.abs() > 0.05 && (sneaked[arm].angles.x - walked).abs() < 1e-4);
    let on = |stance, rise| AnimationInput {
        stance,
        rise,
        ..Default::default()
    };
    assert!((roll(&settle(on(Stance::Swim, 0.0), 1.0)) - 40.0).abs() < 1e-3);
    // Half a block up a ladder of two blocks per cycle: the top of the wave.
    let climbed = settle(on(Stance::Climb, 0.5), 1.0)[hand].angles.x;
    assert!((climbed.to_degrees() - 20.0).abs() < 0.5, "{climbed}");
    assert!(settle(on(Stance::Climb, 0.0), 1.0)[hand].angles.x.abs() < 1e-4);
}
