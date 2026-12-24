use super::*;

fn library() -> ModelLibrary {
    let boxes = [ModelBox {
        from: (-8, 0, -16),
        to: (8, 8, 0),
    }];
    ModelLibrary {
        meshes: vec![mesh(&boxes, [3; 6], 1.0)],
        ..ModelLibrary::default()
    }
}

#[test]
fn a_picture_is_whole_on_both_sides() {
    let picture = ModelBox {
        from: (-2, 0, 0),
        to: (2, 4, 1),
    };
    let mesh = thin_picture(&picture, 3);
    assert_eq!(mesh.corners.len(), 12);
    for corner in &mesh.corners {
        assert!((0.0..=1.0).contains(&corner.uv.x), "{:?}", corner.uv);
        assert!((-1.0..=0.0).contains(&corner.uv.y), "{:?}", corner.uv);
    }
}

#[test]
fn a_box_gives_six_quads_and_turns_with_the_yaw() {
    let models = library();
    let pose = ModelPose {
        position: DVec3::new(10.0, 64.0, 10.0),
        yaw: std::f32::consts::FRAC_PI_2,
        pitch: 0.0,
    };
    let mut out = Vec::new();
    models.place(
        (
            ModelKind::Entity(EntityTypeId(0)),
            pose.into(),
            PackedLight::new(15, 3),
        ),
        DVec3::new(10.0, 60.0, 10.0),
        &mut out,
    );
    assert_eq!(out.len(), 36);
    let farthest_east = out.iter().map(|v| v.position[0]).fold(f32::MIN, f32::max);
    assert!(
        (farthest_east - 1.0).abs() < 1e-5,
        "the front now points east"
    );
    assert!(out.iter().all(|v| v.position[1] >= 4.0 && v.layer == 3));
    assert!(out.iter().all(|v| v.light == [1.0, 0.2]));
    assert!(
        models
            .radius(ModelKind::Entity(EntityTypeId(0)))
            .is_some_and(|r| r > 1.0)
    );
    assert!(models.radius(ModelKind::Entity(EntityTypeId(1))).is_none());
}
