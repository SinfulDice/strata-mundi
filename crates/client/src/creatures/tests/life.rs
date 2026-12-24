use super::*;

#[test]
fn legs_move_with_the_ground_covered_forwards_only() {
    let mut stage = Stage::new();
    let still = walk(&mut stage, 30, DVec3::ZERO);
    assert_ne!(walk(&mut stage, 30, DVec3::NEG_Z * 0.05), still, "walking");
    assert_eq!(walk(&mut stage, 30, DVec3::X * 0.05), still, "pushed aside");
    assert_eq!(walk(&mut stage, 30, DVec3::X * 100.0), still, "teleported");
    assert_eq!(
        walk(&mut stage, 30, DVec3::NEG_Z * 100.0),
        still,
        "teleported ahead"
    );
}

#[test]
fn a_teleported_creature_is_there_at_once() {
    let content = content();
    let mut entities = ClientEntities::default();
    spawn(&mut entities, &content, 1, "strata:cow", DVec3::ZERO);
    entities.moved(NetEntity(1), [1.0, 0.0, 0.0], 0.0);
    assert_eq!(
        entities.pose(NetEntity(1)).unwrap().position.x,
        0.0,
        "it glides"
    );
    entities.moved(NetEntity(1), [50.0, 0.0, 0.0], 1.0);
    let pose = entities.pose(NetEntity(1)).unwrap();
    assert_eq!((pose.position.x, pose.yaw), (50.0, 1.0));
}

#[test]
fn heads_turn_the_short_way() {
    let mut puppet = Puppet::new(NetEntity(1));
    puppet.look(PI - 0.1, 0.0);
    puppet.look(-PI + 0.1, 0.4);
    let still = crate::models::ModelPose {
        position: DVec3::ZERO,
        yaw: 0.0,
        pitch: 0.0,
    };
    puppet.follow(still, still, TICK / 2.0);
    let [yaw, pitch] = puppet.gaze().unwrap();
    assert!((yaw - PI).abs() < 1e-5, "through the south: {yaw}");
    assert!((pitch - 0.2).abs() < 1e-5);
}

#[test]
fn the_dead_fall_before_they_disappear() {
    let mut stage = Stage::new();
    let mut entities = herd(&stage.content, 1, 10.0);
    let id = NetEntity(0);
    entities.advance(FRAME);
    let standing = stage.show(&mut entities).bones.clone();
    entities.acted(id, EntityAction::Die, &stage.content);
    entities.remove(id);
    assert_eq!(entities.iter().count(), 0, "nothing to aim at");
    entities.advance(FRAME);
    assert!(stage.show(&mut entities).instances[0].flash > 0.5);
    for _ in 0..60 {
        entities.advance(FRAME);
        stage.show(&mut entities);
    }
    let body = stage.frame.bones[1];
    assert!(
        body[1][1].abs() < 0.1 && standing[1][1][1] > 0.9,
        "on its side: {body:?}"
    );
    assert_eq!(stage.frame.instances[0].flash, 0.0);
    for _ in 0..60 {
        entities.advance(FRAME);
    }
    assert!(stage.show(&mut entities).instances.is_empty());
    assert!(entities.pose(id).is_none());
    // Without a rig, it goes at once.
    spawn(
        &mut entities,
        &stage.content,
        9,
        "strata:oak_boat",
        DVec3::ZERO,
    );
    entities.acted(NetEntity(9), EntityAction::Hurt, &stage.content);
    assert!(entities.pose(NetEntity(9)).is_some());
    entities.acted(NetEntity(9), EntityAction::Die, &stage.content);
    assert!(entities.pose(NetEntity(9)).is_none());
}

#[test]
fn a_blow_shows_even_after_a_long_time_out_of_view() {
    let mut stage = Stage::new();
    let mut entities = herd(&stage.content, 1, 10.0);
    entities.advance(500.0);
    entities.acted(NetEntity(0), EntityAction::Attack, &stage.content);
    entities.advance(0.2);
    let struck = stage.show(&mut entities).bones.clone();
    let mut calm = herd(&stage.content, 1, 10.0);
    calm.advance(500.0);
    calm.advance(0.2);
    assert_ne!(stage.show(&mut calm).bones, struck);
}

#[test]
fn packs_read_again_give_creatures_their_new_model() {
    let mut stage = Stage::new();
    let mut entities = herd(&stage.content, 2, 10.0);
    entities.advance(FRAME);
    stage.show(&mut entities);
    entities.use_content(&stage.content);
    assert_eq!(stage.show(&mut entities).instances.len(), 2);
}

#[test]
fn a_small_creature_takes_more_steps() {
    let stride = |scale: f32| {
        let mut puppet = Puppet::new(NetEntity(1));
        puppet.resize(scale);
        let content = content();
        let rig = content
            .rigs
            .by_identifier(&"strata:zombie".parse().unwrap());
        let mut at = crate::models::ModelPose {
            position: DVec3::ZERO,
            yaw: 0.0,
            pitch: 0.0,
        };
        let mut poses = Vec::new();
        for _ in 0..200 {
            let before = at;
            at.position += DVec3::NEG_Z * 0.02 * f64::from(scale);
            puppet.follow(before, at, TICK);
            let every = AnimationQuality::Full.refresh(0.0);
            puppet.refresh(rig.unwrap(), every, 0.0, 0.0);
            poses.push(puppet.pose().to_vec());
        }
        poses
    };
    let (usual, small) = (stride(1.0), stride(0.5));
    let gap =
        (usual.iter().flatten().zip(small.iter().flatten())).all(|(a, b)| a.abs_diff_eq(*b, 1e-3));
    assert!(gap, "half the size at half the speed: the same legs");
}

#[test]
fn the_dying_still_disappear_when_packs_are_read_again() {
    let mut stage = Stage::new();
    let mut entities = herd(&stage.content, 1, 10.0);
    let id = NetEntity(0);
    entities.looked(id, 1.0, 0.2);
    entities.acted(id, EntityAction::Die, &stage.content);
    entities.remove(id);
    for _ in 0..30 {
        entities.advance(FRAME);
        stage.show(&mut entities);
    }
    let before = stage.frame.bones.clone();
    entities.use_content(&stage.content);
    assert_eq!(entities.iter().count(), 0, "still nothing to aim at");
    assert_eq!(stage.show(&mut entities).bones, before, "it falls on");
    for _ in 0..90 {
        entities.advance(FRAME);
    }
    assert!(entities.pose(id).is_none());
    // A species that lost its model has no fall to end.
    let mut entities = herd(&stage.content, 1, 10.0);
    entities.acted(id, EntityAction::Die, &stage.content);
    entities.use_content(&Content::load(&PackSet::default(), &PackSet::default()).0);
    assert!(entities.pose(id).is_none());
}

#[test]
fn a_look_outlives_the_packs() {
    let mut stage = Stage::new();
    let mut entities = herd(&stage.content, 1, 10.0);
    entities.looked(NetEntity(0), 1.0, 0.2);
    let mut play = |entities: &mut ClientEntities| {
        for _ in 0..60 {
            entities.advance(FRAME);
            stage.show(entities);
        }
        stage.frame.bones.clone()
    };
    play(&mut entities);
    let mut again = entities.clone();
    again.use_content(&content());
    assert_eq!(play(&mut entities), play(&mut again));
}

#[test]
fn numbers_that_are_not_are_ignored() {
    let mut stage = Stage::new();
    let id = NetEntity(1);
    let mut entities = ClientEntities::default();
    let at = DVec3::new(0.0, 0.0, -10.0);
    spawn(&mut entities, &stage.content, 1, "strata:cow", at);
    let mut calm = entities.clone();
    entities.looked(id, f32::NAN, 0.0);
    entities.looked(id, 0.0, f32::INFINITY);
    entities.moved(id, [f64::NAN, 0.0, 0.0], 0.0);
    entities.moved(id, [0.0, f64::INFINITY, 0.0], 0.0);
    entities.moved(id, at.to_array(), f32::NAN);
    let mut drawn = Vec::new();
    for entities in [&mut entities, &mut calm] {
        entities.looked(id, 1.0, 0.2);
        for _ in 0..30 {
            entities.advance(FRAME);
        }
        let frame = stage.show(entities);
        drawn.push((frame.bones.clone(), frame.instances.clone()));
    }
    assert_eq!(drawn[0], drawn[1]);
    spawn(&mut calm, &stage.content, 2, "strata:cow", DVec3::NAN);
    assert!(calm.pose(NetEntity(2)).is_none());
}

#[test]
fn with_still_limbs_a_walker_falls_from_where_it_stands() {
    let mut stage = Stage::new();
    stage.quality = AnimationQuality::Off;
    let mut entities = herd(&stage.content, 1, 2.0);
    let id = NetEntity(0);
    entities.looked(id, 1.0, 0.5);
    for tick in 1..30 {
        // Near enough for a new pose at every image.
        entities.moved(id, [-1.0, 0.0, -2.0 - f64::from(tick) * 0.08], 0.0);
        entities.advance(TICK);
        stage.show(&mut entities);
    }
    let standing = stage.frame.bones.clone();
    entities.acted(id, EntityAction::Die, &stage.content);
    entities.advance(0.001);
    let falling = &stage.show(&mut entities).bones;
    // Ears and tail hang a little lower when it breathes; legs would swing by 0.4.
    for (a, b) in standing.iter().flatten().zip(falling.iter().flatten()) {
        let turned = (0..3).map(|i| (a[i] - b[i]).abs()).fold(0.0, f32::max);
        assert!(turned < 0.2, "{a:?} {b:?}");
    }
}

#[test]
fn a_creature_holds_itself_and_has_the_size_the_server_says() {
    let mut stage = Stage::new();
    let id = NetEntity(0);
    let settled = |stage: &mut Stage, entities: &mut ClientEntities| {
        for _ in 0..40 {
            entities.advance(FRAME);
            stage.show(entities);
        }
        stage.frame.instances[0].scale
    };
    let mut entities = herd(&stage.content, 1, 10.0);
    settled(&mut stage, &mut entities);
    let standing = stage.frame.bones.clone();
    entities.posed(id, Posture::Sitting, 0.5);
    assert_eq!(settled(&mut stage, &mut entities), 0.5);
    assert_eq!(entities.scale(id), 0.5, "its box too");
    assert_ne!(stage.frame.bones, standing);

    // Out of range and back in, at once as it is.
    entities.remove(id);
    assert_eq!(entities.iter().count(), 0);
    let cow = stage.content.entities.key(&"strata:cow".parse().unwrap());
    let state = EntityState {
        posture: Posture::Sitting,
        scale: 0.5,
        ..EntityState::new(id, cow.unwrap(), [0.0, 0.0, -10.0], 0.0)
    };
    entities.spawn_from(state, &stage.content);
    entities.spawn_from(state, &stage.content);
    assert_eq!(entities.iter().count(), 1, "never twice");
    assert_eq!(settled(&mut stage, &mut entities), 0.5);
}
