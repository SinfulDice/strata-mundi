#![allow(clippy::unwrap_used)]

use super::*;
use crate::entities::ClientEntities;
use std::f32::consts::{PI, TAU};
use std::path::Path;
use strata_core::light::PackedLight;
use strata_core::pack::PackSet;
use strata_core::physics::TICK;
use strata_protocol::{EntityAction, EntityState, NetEntity};

const FRAME: f64 = 1.0 / 60.0;

fn content() -> Content {
    let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../assets/packs");
    let packs = PackSet::discover(&dir, &mut Vec::new());
    Content::load(&packs, &PackSet::default()).0
}

fn spawn(entities: &mut ClientEntities, content: &Content, id: u64, name: &str, at: DVec3) {
    let state = EntityState {
        id: NetEntity(id),
        kind: content.entities.key(&name.parse().unwrap()).unwrap(),
        position: at.to_array(),
        yaw: 0.0,
        item: None,
    };
    entities.spawn_from(state, content);
}

/// Cows in a row before a camera looking north, `distance` blocks away.
fn herd(content: &Content, count: u64, distance: f64) -> ClientEntities {
    let mut entities = ClientEntities::default();
    for id in 0..count {
        let x = (id as f64 / count as f64 - 0.5) * distance;
        let at = DVec3::new(x, 0.0, -distance);
        spawn(&mut entities, content, id, "strata:cow", at);
    }
    entities
}

struct Stage {
    content: Content,
    camera: Camera,
    distance: f32,
    quality: AnimationQuality,
    frame: CreatureFrame,
}

impl Stage {
    fn new() -> Self {
        Self {
            content: content(),
            camera: Camera::new(DVec3::Y * 1.6, 0.0, 0.0, 70.0),
            distance: 64.0,
            quality: AnimationQuality::Full,
            frame: CreatureFrame::default(),
        }
    }

    fn show(&mut self, entities: &mut ClientEntities) -> &CreatureFrame {
        let view = CreatureView {
            content: &self.content,
            camera: &self.camera,
            aspect: 16.0 / 9.0,
            distance: self.distance,
            quality: self.quality,
        };
        entities.show_creatures(&view, |_| PackedLight::OPEN_SKY, &mut self.frame);
        &self.frame
    }
}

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

/// How many cows changed pose at each image of a second.
fn refreshes(stage: &mut Stage, distance: f64) -> Vec<usize> {
    let mut entities = herd(&stage.content, 60, distance);
    let mut last = Vec::new();
    let mut changed = Vec::new();
    for _ in 0..=60 {
        entities.advance(FRAME);
        let frame = stage.show(&mut entities);
        assert_eq!(frame.instances.len(), 60);
        // The nearest first: the order never changes.
        let bones = frame.bones.chunks(frame.bones.len() / 60);
        let bones: Vec<_> = bones.map(<[_]>::to_vec).collect();
        if !last.is_empty() {
            let pairs = bones.iter().zip(&last);
            changed.push(pairs.filter(|(now, before)| now != before).count());
        }
        last = bones;
    }
    changed
}

#[test]
fn distant_creatures_move_less_often_and_not_all_at_once() {
    let mut stage = Stage::new();
    stage.distance = 200.0;
    assert!(
        refreshes(&mut stage, 8.0).iter().all(|&n| n == 60),
        "near: every image"
    );
    for (quality, distance, rate) in [
        (AnimationQuality::Full, 40.0, 15),
        (AnimationQuality::Full, 100.0, 8),
        (AnimationQuality::Reduced, 40.0, 5),
    ] {
        stage.quality = quality;
        let changed = refreshes(&mut stage, distance);
        let total: usize = changed.iter().sum();
        assert!(
            total.abs_diff(60 * rate) <= 60,
            "{quality:?} at {distance}: {total}"
        );
        let most = changed.iter().max().unwrap();
        assert!(*most <= rate * 3, "{most} at once for {rate} a second");
    }
    stage.quality = AnimationQuality::Off;
    assert_eq!(
        refreshes(&mut stage, 8.0).iter().sum::<usize>(),
        0,
        "still limbs"
    );
}

#[test]
fn quality_lowers_with_the_distance_without_a_step_in_detail() {
    for quality in AnimationQuality::ALL {
        let mut last = quality.refresh(0.0);
        assert_eq!((last.period, last.detail), (0.0, 1.0));
        for step in 1..1000 {
            let next = quality.refresh(step as f32 * 0.1);
            assert!(next.period >= last.period);
            assert!((0.0..0.02).contains(&(last.detail - next.detail)));
            last = next;
        }
        assert_eq!(last.detail, 0.0);
        assert!(quality.refresh(f32::INFINITY).period.is_finite());
    }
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
    // A caller that adds more by hand is refused.
    let pose = vec![Default::default(); 64];
    let cow = frame.batches[0].rig;
    let skin = stage.content.rigs.get(cow).unwrap().skin;
    for _ in 0..2 {
        let light = (PackedLight::DARK, 0.0);
        stage
            .frame
            .add((cow, skin), &pose, (Vec3::ZERO, 0.0), light);
    }
    assert!(stage.frame.bones.len() <= MAX_BONES_DRAWN);
}

#[test]
fn something_added_by_hand_joins_its_batch() {
    let mut stage = Stage::new();
    let mut entities = herd(&stage.content, 2, 10.0);
    let cow = stage.show(&mut entities).batches[0].rig;
    let rig = stage.content.rigs.get(cow).unwrap();
    let mut pose = Vec::new();
    rig.rest_pose(&mut pose);
    let light = (PackedLight::DARK, 0.0);
    (stage.frame).add((cow, rig.skin), &pose, (Vec3::ZERO, 0.0), light);
    stage.frame.batch();
    assert_eq!(stage.frame.instances.len(), 3);
    assert_eq!(stage.frame.batches[0].instances, 0..3);
}

#[test]
fn a_running_frame_keeps_its_memory() {
    let mut stage = Stage::new();
    let mut entities = herd(&stage.content, 100, 30.0);
    let mut memory = Vec::new();
    for _ in 0..120 {
        entities.advance(FRAME);
        let frame = stage.show(&mut entities);
        memory.push((
            (frame.bones.as_ptr(), frame.bones.capacity()),
            (frame.instances.as_ptr(), frame.instances.capacity()),
            (frame.batches.as_ptr(), frame.batches.capacity()),
        ));
    }
    assert!(memory.iter().all(|m| *m == memory[0]));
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

/// The bones of the only creature after `ticks` of `step` blocks, one image per tick.
fn walk(stage: &mut Stage, ticks: u32, step: DVec3) -> Vec<BoneRows> {
    stage.distance = 1e9;
    let mut entities = ClientEntities::default();
    spawn(
        &mut entities,
        &stage.content,
        1,
        "strata:zombie",
        DVec3::NEG_Z * 10.0,
    );
    for tick in 1..=ticks {
        let at = DVec3::NEG_Z * 10.0 + step * f64::from(tick);
        entities.moved(NetEntity(1), at.to_array(), 0.0);
        entities.advance(TICK);
        stage.camera.position = at - DVec3::NEG_Z * 10.0;
        stage.show(&mut entities);
    }
    stage.frame.bones.clone()
}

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
