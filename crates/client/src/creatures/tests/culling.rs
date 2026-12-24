use super::*;

/// Every corner of what the frame draws of `rig`, relative to the camera, as the shader
/// places them.
fn corners(content: &Content, frame: &CreatureFrame) -> Vec<Vec3> {
    let mut corners = Vec::new();
    for batch in &frame.batches {
        let rig = content.rigs.get(batch.rig).unwrap();
        let range = batch.instances.start as usize..batch.instances.end as usize;
        for instance in &frame.instances[range] {
            let [sin, cos] = instance.facing;
            for (index, corner) in rig
                .quads()
                .flat_map(|q| q.corners.map(|(c, _)| (q.bone, c)))
            {
                let bone = frame.bones[instance.first_bone as usize + index];
                let p = Vec3::from(bone.map(|row| corner.extend(1.0).dot(row.into())));
                let turned = Vec3::new(p.x * cos - p.z * sin, p.y, p.x * sin + p.z * cos);
                corners.push(Vec3::from(instance.position) + turned);
            }
        }
    }
    corners
}

#[test]
fn no_creature_vanishes_while_a_part_of_it_is_on_screen() {
    let mut stage = Stage::new();
    let (mut shown, mut hidden) = (0, 0);
    for step in 0..720 {
        let angle = step as f32 / 720.0 * TAU;
        let mut entities = ClientEntities::default();
        let name = ["strata:cow", "strata:zombie"][step % 2];
        let far = 1.5 + f64::from(step as u32 % 5) * 3.0;
        spawn(
            &mut entities,
            &stage.content,
            0,
            name,
            DVec3::new(0.0, 0.0, -far),
        );
        entities.moved(NetEntity(0), [0.0, 0.0, -far], angle * 7.0);
        if step % 3 == 0 {
            entities.acted(NetEntity(0), EntityAction::Die, &stage.content);
        }
        entities.looked(NetEntity(0), angle * 3.0, 1.0);
        entities.acted(NetEntity(0), EntityAction::Attack, &stage.content);
        entities.advance(0.05 + f64::from(step as u32 % 9) * 0.1);
        // Drawn from a camera that sees everything near it, then told to the real one.
        stage.camera.yaw = 0.0;
        stage.show(&mut entities);
        let all = corners(&stage.content, &stage.frame);
        assert!(!all.is_empty());
        stage.camera.yaw = angle;
        stage.camera.pitch = (angle * 5.0).sin() * 0.6;
        let projection = stage.camera.view_projection(16.0 / 9.0);
        let visible = all.iter().any(|corner| {
            let clip = projection * corner.extend(1.0);
            clip.w > 0.05 && clip.x.abs() <= clip.w && clip.y.abs() <= clip.w
        });
        let drawn = !stage.show(&mut entities).instances.is_empty();
        assert!(drawn || !visible, "{name} at {far} seen from {angle}");
        shown += u32::from(drawn);
        hidden += u32::from(!drawn);
        stage.camera.pitch = 0.0;
    }
    assert!(
        hidden > 200 && shown > 200,
        "{hidden} culled, {shown} drawn"
    );
}

#[test]
fn far_creatures_are_not_drawn_and_near_ones_come_first() {
    let mut stage = Stage::new();
    let mut entities = ClientEntities::default();
    for (id, far) in [(1, 30.0), (2, 10.0), (3, 65.0)] {
        spawn(
            &mut entities,
            &stage.content,
            id,
            "strata:cow",
            DVec3::new(0.0, 0.0, -far),
        );
    }
    spawn(
        &mut entities,
        &stage.content,
        4,
        "strata:zombie",
        DVec3::new(0.0, 0.0, -20.0),
    );
    let frame = stage.show(&mut entities);
    let depths: Vec<_> = frame.instances.iter().map(|i| i.position[2]).collect();
    assert_eq!(depths, [-10.0, -30.0, -20.0]);
    let counts: Vec<_> = frame.batches.iter().map(|b| b.instances.clone()).collect();
    assert_eq!(counts, [0..2, 2..3], "one draw per rig");
}

#[test]
fn more_creatures_than_the_card_takes_leave_out_the_farthest() {
    let mut stage = Stage::new();
    stage.distance = 1000.0;
    let mut entities = ClientEntities::default();
    for id in 0..3000 {
        let at = DVec3::new(0.0, 0.0, -10.0 - id as f64 * 0.1);
        spawn(&mut entities, &stage.content, id, "strata:cow", at);
    }
    let frame = stage.show(&mut entities);
    assert!(frame.bones.len() <= MAX_BONES_DRAWN);
    let drawn = frame.instances.len();
    assert!((1000..3000).contains(&drawn), "{drawn}");
    let farthest = frame
        .instances
        .iter()
        .map(|i| -i.position[2])
        .fold(0.0, f32::max);
    assert!((farthest - (10.0 + (drawn - 1) as f32 * 0.1)).abs() < 1e-2);
    // The player, added last, still has room; what does not fit is refused as a whole.
    let cow = frame.batches[0].rig;
    let pose = vec![Default::default(); 64];
    let mut one = still(cow, &pose);
    assert!((0..2).all(|_| stage.frame.add(Layer::View, &one)));
    let bones = stage.frame.bones.len();
    let pose = vec![Default::default(); MAX_BONES_DRAWN - bones + 1];
    one.pose = &pose;
    assert!(!stage.frame.add(Layer::View, &one));
    assert_eq!(stage.frame.bones.len(), bones);
}

#[test]
fn far_from_the_origin_a_creature_does_not_shake() {
    let mut stage = Stage::new();
    let away = DVec3::new(20_000_000.0, 0.0, -20_000_000.0);
    stage.camera.position += away;
    let mut entities = ClientEntities::default();
    let at = away + DVec3::new(0.25, 0.0, -8.125);
    spawn(&mut entities, &stage.content, 1, "strata:cow", at);
    let position = stage.show(&mut entities).instances[0].position;
    assert_eq!(position, [0.25, -1.6, -8.125]);
}

#[test]
fn a_large_creature_is_seen_whole_and_from_farther() {
    let mut stage = Stage::new();
    let mut entities = ClientEntities::default();
    // Its feet well below the image: only a giant's head shows.
    let at = DVec3::new(0.0, -14.0, -10.0);
    spawn(&mut entities, &stage.content, 1, "strata:cow", at);
    assert!(stage.show(&mut entities).instances.is_empty());
    entities.posed(NetEntity(1), Posture::Standing, 10.0);
    assert_eq!(stage.show(&mut entities).instances[0].scale, 10.0);
    let far = DVec3::new(0.0, 0.0, -100.0);
    spawn(&mut entities, &stage.content, 1, "strata:cow", far);
    assert!(stage.show(&mut entities).instances.is_empty());
    entities.posed(NetEntity(1), Posture::Standing, 2.0);
    assert_eq!(stage.show(&mut entities).instances.len(), 1);
    entities.posed(NetEntity(1), Posture::Standing, f32::NAN);
    assert_eq!(stage.show(&mut entities).instances[0].scale, 2.0);
}
