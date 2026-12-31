use super::*;
mod extent;
mod format;
mod playing;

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
    if let Some(message) = Motion::unmoved(&animation, &def).pop() {
        return Err(message);
    }
    rig.motion = Motion::bind(&animation, &def, &rig.bones);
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
            drawing: (4.2..5.0).contains(&time),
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
