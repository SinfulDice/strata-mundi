use super::*;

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
fn a_creature_that_looks_near_moves_at_every_image() {
    let mut stage = Stage::new();
    stage.distance = 200.0;
    let total = |stage: &mut Stage| refreshes(stage, 40.0).iter().sum::<usize>();
    let plain = total(&mut stage);
    // Narrow enough to see it as from 5 blocks, wide enough for the herd.
    stage.camera.fov_y_degrees = 160.0;
    stage.camera.zoom = 70.0 / 160.0;
    assert!(total(&mut stage) > plain * 3);
}
