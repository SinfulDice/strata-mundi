use super::*;
use crate::camera::Camera;
use crate::creatures::{CreatureFrame, Layer};
use crate::models::ModelKind;
use glam::Vec3;
use std::path::Path;
use strata_core::content::EquipSlot;
use strata_core::light::PackedLight;
use strata_core::pack::PackSet;

fn content() -> Content {
    let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../assets/packs");
    let packs = PackSet::discover(&dir, &mut Vec::new());
    Content::load(&packs, &PackSet::default()).0
}

fn item(content: &Content, name: &str) -> Option<ItemId> {
    Some(content.items.key(&name.parse().unwrap()).unwrap())
}

fn frame(held: [Option<ItemId>; 2]) -> PlayerFrame {
    PlayerFrame {
        view: PlayerView {
            held,
            ..PlayerView::default()
        },
        feet: DVec3::ZERO,
        look: [0.0, 0.0],
        seat_yaw: None,
        sway: true,
        tension: None,
    }
}

const DT: f32 = 1.0 / 60.0;

/// Goes at `velocity`, looking at `yaw`, for a second.
fn walk(avatar: &mut Avatar, content: &Content, mut now: PlayerFrame, velocity: DVec3) {
    for step in 0..60 {
        now.feet = velocity * f64::from(step) * f64::from(DT);
        avatar.advance(content, &now, DT);
    }
}

#[test]
fn a_rider_faces_the_way_of_the_mount_wherever_they_look() {
    let content = content();
    let mut avatar = Avatar::default();
    for step in 0..8_u8 {
        let yaw = f32::from(step) * 0.8;
        let mut now = frame([None; 2]);
        now.view.posture = Posture::Riding;
        now.look = [yaw + 0.5, 0.0];
        now.seat_yaw = Some(yaw);
        walk(&mut avatar, &content, now, DVec3::X * 8.0);
        assert_eq!(avatar.facing, yaw);
    }
}

#[test]
fn the_body_turns_where_it_goes_within_reach_of_the_neck() {
    let content = content();
    for (velocity, expected) in [
        (DVec3::new(0.0, 0.0, -4.0), 0.0),
        (DVec3::new(3.0, 0.0, -3.0), std::f32::consts::FRAC_PI_4),
        (DVec3::new(4.0, 0.0, 0.0), MAX_TWIST),
        // Backwards: the body does not turn round.
        (DVec3::new(0.0, 0.0, 4.0), 0.0),
        (DVec3::new(3.0, 0.0, 3.0), -std::f32::consts::FRAC_PI_4),
    ] {
        let mut avatar = Avatar::default();
        walk(&mut avatar, &content, frame([None; 2]), velocity);
        let gap = shortest_turn(expected, avatar.facing).abs();
        assert!(gap < 0.02, "{velocity}: {} for {expected}", avatar.facing);
    }
}

#[test]
fn a_working_or_seated_body_faces_what_it_does() {
    let content = content();
    let mut now = frame([None; 2]);
    now.look = [1.0, 0.0];
    now.view.task = Some(Task::Mining);
    let mut avatar = Avatar::default();
    walk(&mut avatar, &content, now, DVec3::new(0.0, 0.0, 4.0));
    assert!((avatar.facing - 1.0).abs() < 0.02);
    now.seat_yaw = Some(-1.5);
    walk(&mut avatar, &content, now, DVec3::ZERO);
    assert_eq!(avatar.facing, -1.5);
}

#[test]
fn another_item_comes_up_once_the_first_is_down() {
    let content = content();
    let sword = item(&content, "strata:iron_sword");
    let stone = item(&content, "strata:stone");
    let mut avatar = Avatar::default();
    avatar.advance(&content, &frame([sword, None]), DT);
    assert_eq!(avatar.shown[0], sword, "there from the start");
    let mut frames = 0;
    while avatar.shown[0] != stone {
        avatar.advance(&content, &frame([stone, None]), DT);
        frames += 1;
        assert!(frames < 60, "never changes");
    }
    assert!(frames > 5, "at once");
    // Changed several times on the way: the last one is shown in the end.
    for held in [sword, stone, None, sword] {
        avatar.advance(&content, &frame([held, None]), DT);
    }
    for _ in 0..60 {
        avatar.advance(&content, &frame([sword, None]), DT);
    }
    assert_eq!(avatar.shown[0], sword);
}

#[test]
fn body_and_hands_hold_things_with_finite_matrices() {
    let content = content();
    let held = [
        item(&content, "strata:iron_pickaxe"),
        item(&content, "strata:torch"),
    ];
    let mut avatar = Avatar::default();
    let eyes = DVec3::new(0.0, 1.62, 0.0);
    let camera = Camera::new(eyes, 0.0, 0.0, 70.0);
    let around = Surroundings {
        content: &content,
        camera: &camera,
        light: PackedLight::OPEN_SKY,
        hand_light: 0.0,
        equipment: true,
        body: true,
        hands: true,
    };
    for posture in [
        Posture::Standing,
        Posture::Airborne,
        Posture::Swimming,
        Posture::Climbing,
        Posture::Sitting,
    ] {
        let mut now = frame(held);
        now.view.posture = posture;
        avatar.act(&content, EntityAction::Attack);
        walk(&mut avatar, &content, now, DVec3::new(0.0, 1.0, -3.0));
        let mut image = CreatureFrame::default();
        let body = avatar.show_body(&around, &mut image);
        let hands = avatar.show_hands(&around, &mut image);
        image.batch();
        assert_eq!((body.len(), hands.len()), (2, 2));
        assert!(body.iter().all(|(_, place, _)| place.matrix.is_finite()));
        for (kind, matrix, _) in &hands {
            assert!(matches!(kind, ModelKind::Held(..)));
            assert!(matrix.is_finite());
            let middle = matrix.transform_point3(Vec3::splat(0.5));
            assert!(middle.z < -0.2 && middle.length() < 1.6, "{middle}");
        }
        let layers: Vec<Layer> = image.batches.iter().map(|b| b.layer).collect();
        assert_eq!(layers, [Layer::World, Layer::View]);
    }
}

#[test]
fn the_local_player_is_drawn_where_they_are_at_once() {
    let content = content();
    let mut avatar = Avatar::default();
    let mut now = frame([None; 2]);
    for step in 0..10 {
        now.feet = DVec3::new(0.0, 0.0, f64::from(step) * -0.07);
        now.look = [step as f32 * 0.05, 0.1];
        avatar.advance(&content, &now, DT);
        assert_eq!(avatar.feet, Some(now.feet));
        assert_eq!(avatar.body.gaze(), Some(now.look));
    }
}

#[test]
fn a_pack_without_arms_keeps_the_body() {
    let mut content = content();
    let mut rigs = strata_core::content::Registry::default();
    for (_, name, rig) in content.rigs.iter() {
        if name.to_string() != HANDS_RIG {
            rigs.insert(name.clone(), rig.clone()).unwrap();
        }
    }
    content.rigs = rigs;
    let mut avatar = Avatar::default();
    avatar.advance(&content, &frame([None; 2]), DT);
    let (id, rig) = rig_of(&content, BODY_RIG).unwrap();
    assert_eq!(avatar.body.pose().len(), rig.bones.len());
    assert!(content.rigs.get(id).is_some());
    assert!(avatar.hands.pose().is_empty());
}

fn dressed(content: &Content, names: &[&str]) -> PlayerFrame {
    let mut now = frame([None; 2]);
    for name in names {
        let id = item(content, name).unwrap();
        let slot = content.items.get(id).unwrap().equip.unwrap();
        let place = EquipSlot::SEEN.iter().position(|seen| *seen == slot);
        now.view.worn[place.unwrap()] = Some(id.into());
    }
    now
}

fn worn_rigs(avatar: &Avatar, content: &Content, model: usize) -> Vec<String> {
    let layers = avatar.outfits[model].layers().iter();
    let name = |id| content.rigs.identifier(id).unwrap().name().to_owned();
    layers.map(|worn| name(worn.rig)).collect()
}

#[test]
fn what_is_put_on_and_taken_off_shows_in_the_same_image() {
    let mut content = content();
    let mut avatar = Avatar::default();
    let full = dressed(
        &content,
        &["strata:iron_plate_chestplate", "strata:iron_plate_boots"],
    );
    avatar.advance(&content, &full, DT);
    assert_eq!(
        worn_rigs(&avatar, &content, 0),
        ["plate_boots", "plate_chest"]
    );
    assert_eq!(worn_rigs(&avatar, &content, 1), ["plate_sleeves"]);
    // The chest piece breaks.
    let boots = dressed(&content, &["strata:iron_plate_boots"]);
    avatar.advance(&content, &boots, DT);
    assert_eq!(worn_rigs(&avatar, &content, 0), ["plate_boots"]);
    assert!(worn_rigs(&avatar, &content, 1).is_empty());
    // The packs are read again, without the looks.
    content.worn_looks = strata_core::content::WornLooks::default();
    avatar.forget_outfit();
    avatar.advance(&content, &boots, DT);
    assert!(worn_rigs(&avatar, &content, 0).is_empty(), "nothing shown");
}

#[test]
fn clothes_add_models_but_no_bones_and_can_be_hidden() {
    let content = content();
    let now = dressed(
        &content,
        &[
            "strata:diamond_plate_helmet",
            "strata:diamond_plate_chestplate",
            "strata:diamond_plate_leggings",
            "strata:diamond_plate_boots",
            "strata:amulet_of_short_breath",
            "strata:vial_belt",
            "strata:wool_cloak",
            "strata:diamond_backpack",
        ],
    );
    let mut avatar = Avatar::default();
    avatar.advance(&content, &now, DT);
    let eyes = Camera::new(DVec3::Y * 1.62, 0.0, 0.0, 70.0);
    let drawn = |equipment| {
        let around = Surroundings {
            content: &content,
            camera: &eyes,
            light: PackedLight::OPEN_SKY,
            hand_light: 0.0,
            equipment,
            body: true,
            hands: true,
        };
        let mut image = CreatureFrame::default();
        avatar.show_body(&around, &mut image);
        image.batch();
        (image.bones.len(), image.instances.len())
    };
    let bones = rig_of(&content, BODY_RIG).unwrap().1.bones.len();
    assert!(bones <= 12, "{bones} bones for a player");
    // Four pieces, a belt, a collar, a backpack.
    assert_eq!(drawn(true), (bones, 8));
    assert_eq!(drawn(false), (bones, 1));
}

/// Their things are gone before they have fallen, and packs may be read again meanwhile.
#[test]
fn the_dead_fall_in_their_armour_and_lie_on_their_backpack() {
    let content = content();
    let mut avatar = Avatar::default();
    let worn = ["strata:iron_plate_chestplate", "strata:iron_backpack"];
    avatar.advance(&content, &dressed(&content, &worn), DT);
    avatar.act(&content, EntityAction::Die);
    for image in 0..90 {
        if image == 30 {
            avatar.forget_outfit();
        }
        avatar.advance(&content, &frame([None; 2]), DT);
    }
    assert_eq!(worn_rigs(&avatar, &content, 0), ["plate_chest", "backpack"]);
    let eyes = Camera::new(DVec3::Y * 1.62, 0.0, 0.0, 70.0);
    let height = |equipment| {
        let around = Surroundings {
            content: &content,
            camera: &eyes,
            light: PackedLight::OPEN_SKY,
            hand_light: 0.0,
            equipment,
            body: true,
            hands: false,
        };
        let mut image = CreatureFrame::default();
        avatar.show_body(&around, &mut image);
        image.batch();
        image.instances[0].position[1] + 1.62
    };
    // A backpack is a quarter of a block thick.
    assert!((0.2..0.4).contains(&height(true)), "{}", height(true));
    assert!((0.0..0.15).contains(&height(false)), "{}", height(false));
}

#[test]
fn a_tint_reaches_the_card() {
    let content = content();
    let mut now = dressed(&content, &["strata:cloth_hood"]);
    let mut avatar = Avatar::default();
    avatar.advance(&content, &now, DT);
    assert_eq!(avatar.outfits[0].layers()[0].tint, [1.0; 3]);
    for seen in now.view.worn.iter_mut().flatten() {
        seen.tint = Some([255, 0, 0]);
    }
    avatar.advance(&content, &now, DT);
    let hood = avatar.outfits[0].layers()[0];
    assert_eq!(hood.tint, strata_core::content::dye_factors([255, 0, 0]));
    let skin = content.skins.identifier(hood.skin).unwrap();
    assert!(skin.name().starts_with("dyed__"), "{skin}");
}

#[test]
fn a_head_worn_takes_the_place_of_ones_own_without_more_than_its_model() {
    let content = content();
    let eyes = Camera::new(DVec3::Y * 1.62, 0.0, 0.0, 70.0);
    for head in content.heads.iter() {
        let now = dressed(&content, &[&head.name.to_string()]);
        let mut avatar = Avatar::default();
        avatar.advance(&content, &now, DT);
        let drawn = |equipment| {
            let around = Surroundings {
                content: &content,
                camera: &eyes,
                light: PackedLight::OPEN_SKY,
                hand_light: 0.0,
                equipment,
                body: true,
                hands: true,
            };
            let mut image = CreatureFrame::default();
            avatar.show_body(&around, &mut image);
            image.batch();
            image
        };
        let worn = drawn(true);
        assert_eq!(worn.instances.len(), 2, "{}", head.name);
        assert!(worn.batches.iter().any(|batch| Some(batch.rig) == head.rig));
        assert!(worn.bones.iter().flatten().flatten().all(|v| v.is_finite()));
        // Hidden, the player has their own head again.
        let bare = drawn(false);
        assert_eq!(bare.instances.len(), 1);
        assert_ne!(bare.bones[..], worn.bones[..bare.bones.len()]);
    }
}
