use super::*;
use std::f32::consts::PI;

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
