use super::*;

fn floor(_: i32, y: i32, _: i32) -> bool {
    y < 0
}

fn settings() -> MovementSettings {
    MovementSettings {
        can_fly: true,
        step_up: true,
        auto_jump: false,
        speed: 1.0,
        ..MovementSettings::default()
    }
}

fn forward() -> MoveInput {
    MoveInput {
        wish: [0.0, 1.0],
        ..MoveInput::default()
    }
}

#[test]
fn prediction_matches_a_server_running_the_same_inputs() {
    let start = Body::at(DVec3::new(0.5, 0.0, 0.5));
    let mut client = LocalPlayer::new(start, settings());
    let mut sent = client.advance(0.25, forward(), &floor);
    sent.extend(client.advance(0.25, forward(), &floor));
    assert_eq!(sent.len(), 10);
    let mut server = start;
    for (_, input) in &sent[..6] {
        step(&mut server, input, &settings(), &floor);
    }
    let predicted = client.body;
    client.reconcile(sent[5].0, (server, None), |_| floor);
    assert!(client.body.position.distance(predicted.position) < 1e-9);
}

#[test]
fn server_corrections_win() {
    let mut client = LocalPlayer::new(Body::at(DVec3::ZERO), settings());
    let sent = client.advance(0.2, forward(), &floor);
    let mut forced = Body::at(DVec3::new(100.0, 0.0, 0.0));
    forced.on_ground = true;
    client.reconcile(sent.last().unwrap().0, (forced, None), |_| floor);
    assert_eq!(client.body.position, forced.position);
}

#[test]
fn replayed_inputs_see_the_block_before_the_click() {
    let start = Body::at(DVec3::new(0.5, 0.0, 0.5));
    let hole = |x: i32, y: i32, z: i32| y < 0 && (x, y, z) != (0, -1, 0);
    let mut client = LocalPlayer::new(start, settings());
    let before = client.advance(0.1, MoveInput::default(), &floor);
    let click = client.last_input();
    client.advance(0.1, MoveInput::default(), &hole);
    let predicted = client.body;
    assert!(predicted.position.y < 0.0, "falls into the hole");
    let mut server = start;
    step(&mut server, &before[0].1, &settings(), &floor);
    let terrain_at = |input: u32| {
        move |x, y, z| match input <= click {
            true => floor(x, y, z),
            false => hole(x, y, z),
        }
    };
    client.reconcile(before[0].0, (server, None), terrain_at);
    assert!(client.body.position.distance(predicted.position) < 1e-9);
}

#[test]
fn small_corrections_fade_out_large_ones_snap() {
    let mut client = LocalPlayer::new(Body::at(DVec3::ZERO), settings());
    let sent = client.advance(0.05, MoveInput::default(), &floor);
    let drawn = client.eyes();
    let mut server = client.body;
    server.position.x += 0.5;
    client.reconcile(sent[0].0, (server, None), |_| floor);
    assert!(client.eyes().distance(drawn) < 1e-9, "no jump on screen");
    client.advance(0.5, MoveInput::default(), &floor);
    assert!(
        client.eyes().distance(client.body.eyes()) < 0.01,
        "faded out"
    );
    server = client.body;
    server.position.x += 50.0;
    client.reconcile(client.last_input(), (server, None), |_| floor);
    assert_eq!(client.eyes(), server.eyes(), "a teleport is not smoothed");
}

#[test]
fn a_rider_follows_the_server_without_walking() {
    let mut client = LocalPlayer::new(Body::at(DVec3::ZERO), settings());
    client.riding = true;
    let sent = client.advance(0.2, forward(), &floor);
    assert_eq!(client.body.position, DVec3::ZERO, "inputs only steer");
    let seat = Body::at(DVec3::new(3.0, 1.0, 0.0));
    client.reconcile(sent[0].0, (seat, None), |_| floor);
    assert_eq!(
        client.body.position, seat.position,
        "no replay while riding"
    );
}

#[test]
fn double_jump_toggles_flight() {
    let mut client = LocalPlayer::new(Body::at(DVec3::ZERO), settings());
    let jump = MoveInput {
        jump: true,
        ..MoveInput::default()
    };
    client.advance(0.05, jump, &floor);
    client.advance(0.05, MoveInput::default(), &floor);
    let sent = client.advance(0.05, jump, &floor);
    assert!(sent.iter().any(|(_, i)| i.toggle_flight));
    assert!(client.body.flying);
}

#[test]
fn double_jump_survives_frames_without_a_tick() {
    let mut client = LocalPlayer::new(Body::at(DVec3::ZERO), settings());
    let jump = MoveInput {
        jump: true,
        ..MoveInput::default()
    };
    let frame = 1.0 / 144.0;
    let mut sent = Vec::new();
    for held in [
        true, true, false, false, true, false, false, false, false, false, false,
    ] {
        let input = if held { jump } else { MoveInput::default() };
        sent.extend(client.advance(frame, input, &floor));
    }
    assert!(sent.iter().any(|(_, i)| i.toggle_flight));
}

fn pony() -> (Handling, Ride) {
    let stature = strata_core::physics::Stature {
        width: 1.4,
        height: 1.6,
        eyes: 1.5,
    };
    let handling = Handling {
        stature,
        seat: 0.9,
        speed: 9.0,
        trot: 0.5,
        aside: 0.3,
        swim: 3.0,
        jump: 2.0,
        charge: 6,
        step: 1.0,
        turn: 0.3,
        grip: 0.4,
        gravity: 32.0,
        floats: true,
    };
    let ride = Ride {
        body: Body::at(DVec3::new(0.5, 0.0, 0.5)),
        yaw: 0.0,
        charge: 0,
    };
    (handling, ride)
}

#[test]
fn a_mount_is_foreseen_as_the_server_moves_it_jump_included() {
    let (handling, ride) = pony();
    let mut client = LocalPlayer::new(Body::at(DVec3::ZERO), settings());
    client.ride(Some((handling, ride)));
    let gallop = |jump| MoveInput {
        jump,
        sprint: true,
        yaw: 0.7,
        ..forward()
    };
    let mut sent = client.advance(0.25, gallop(false), &floor);
    sent.extend(client.advance(0.25, gallop(true), &floor));
    let mut server = ride;
    for (_, input) in &sent[..7] {
        step_ride(&mut server, input, &handling, &floor);
    }
    sent.extend(client.advance(0.25, gallop(false), &floor));
    let foreseen = client.body.position;
    assert!(foreseen.y > 1.2, "it leapt: {foreseen}");
    let answer = (Body::at(server.seat(&handling)), Some(server));
    client.reconcile(sent[6].0, answer, |_| floor);
    assert!(client.body.position.distance(foreseen) < 1e-9);
    let (feet, yaw) = client.mount_place().unwrap();
    assert!((feet.y + 0.9 + EYE_HEIGHT - client.eyes().y).abs() < 1e-9);
    assert!((yaw - 0.7).abs() < 1e-5);
    client.ride(None);
    assert!(client.mount_place().is_none() && client.jump_charge().is_none());
}
