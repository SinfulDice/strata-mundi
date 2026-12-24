use super::*;

#[test]
fn something_added_by_hand_joins_its_batch() {
    let mut stage = Stage::new();
    let mut entities = herd(&stage.content, 2, 10.0);
    let cow = stage.show(&mut entities).batches[0].rig;
    let rig = stage.content.rigs.get(cow).unwrap();
    let mut pose = Vec::new();
    rig.rest_pose(&mut pose);
    stage.frame.add(Layer::World, &still(cow, &pose));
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

/// A species and what is worn over its rig, from the packs `core` is tested with.
fn dressed(worn: &str, margin: f32) -> (Stage, ClientEntities) {
    let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("../core/tests/fixtures/rigs");
    let packs = PackSet::named(&dir, &["base".to_owned()], &mut Vec::new());
    let content = Content::load(&packs, &PackSet::default()).0;
    let mut entities = ClientEntities::default();
    let at = DVec3::NEG_Z * 5.0;
    spawn(&mut entities, &content, 1, "base:beast", at);
    let worn = Worn {
        rig: worn.parse().unwrap(),
        skin: Some("base:blue".parse().unwrap()),
        tint: None,
    };
    entities.dress(NetEntity(1), vec![worn], margin, &content);
    let stage = Stage {
        content,
        ..Stage::new()
    };
    (stage, entities)
}

#[test]
fn what_is_worn_shares_the_matrices_of_the_pose() {
    let (mut stage, mut entities) = dressed("base:armour", 0.0);
    for _ in 0..2 {
        let frame = stage.show(&mut entities);
        assert_eq!((frame.instances.len(), frame.bones.len()), (2, 1));
        assert!(frame.instances.iter().all(|i| i.first_bone == 0));
        assert_eq!(frame.batches.len(), 2, "one draw per rig");
        // Numbers may change with the packs: names are looked up again.
        entities.use_content(&stage.content);
    }
}

#[test]
fn what_was_made_for_another_rig_is_not_drawn() {
    let (mut stage, mut entities) = dressed("base:other", 0.0);
    assert_eq!(stage.show(&mut entities).instances.len(), 1);
}

#[test]
fn a_creature_stays_while_what_it_wears_or_holds_may_show() {
    for (worn, margin, drawn) in [
        ("base:other", 0.0, false),
        ("base:armour", 0.0, true),
        ("base:other", 1.0, true),
    ] {
        let (mut stage, mut entities) = dressed(worn, margin);
        // Just past the right edge of the image, which it does not touch.
        let half = (35_f64.to_radians().tan() * 16.0 / 9.0).atan();
        let reach = |name: &str| {
            let rig = stage.content.rigs.by_identifier(&name.parse().unwrap());
            f64::from(rig.unwrap().reach(false).radius)
        };
        let (bare, armoured) = (reach("base:beast"), reach("base:armour"));
        // The box of the cylinder leaves the image `gap` away from its edge.
        let gap = (bare + armoured) / 2.0 * (half.cos() + half.sin());
        let at = DVec3::new(half.sin(), 0.0, -half.cos()) * 5.0
            + DVec3::new(half.cos(), 0.0, half.sin()) * gap;
        entities.moved(NetEntity(1), at.to_array(), 0.0);
        entities.advance(1.0);
        let count = stage.show(&mut entities).instances.len();
        assert_eq!(count > 0, drawn, "{worn}, {margin}");
    }
}

#[test]
fn worn_things_count_in_what_the_card_takes() {
    let mut frame = CreatureFrame::default();
    let cost = Cost {
        bones: 1,
        models: 9,
    };
    for id in 0..1000 {
        frame.consider(NetEntity(id), Some(id as f32), cost);
    }
    frame.keep_nearest();
    let kept = (0..).take_while(|&i| frame.candidate(i).is_some()).count();
    assert_eq!(kept, (MAX_MODELS_DRAWN - 64) / 9);
}
