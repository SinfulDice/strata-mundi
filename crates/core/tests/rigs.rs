#![allow(clippy::unwrap_used)]

use std::path::Path;
use strata_core::content::{Content, SkinId};
use strata_core::pack::PackSet;
use strata_core::rig::{AnimationInput, AnimationState, AttachPoint, Cube, Rig};
use strata_core::texture::{Rgba, RgbaImage, unfold};

/// The packs `names` of the `rigs` fixtures, last wins.
fn load(names: &[&str]) -> (Content, Vec<String>) {
    let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/rigs");
    let names: Vec<String> = names.iter().map(|n| (*n).to_owned()).collect();
    let mut errors = Vec::new();
    let packs = PackSet::named(&dir, &names, &mut errors);
    let (content, more) = Content::load(&packs, &PackSet::default());
    errors.extend(more);
    (content, errors.iter().map(ToString::to_string).collect())
}

fn game() -> Content {
    let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../assets/packs");
    let packs = PackSet::discover(&dir, &mut Vec::new());
    let (content, errors) = Content::load(&packs, &PackSet::default());
    assert!(errors.is_empty(), "{errors:#?}");
    content
}

fn rig<'a>(content: &'a Content, name: &str) -> &'a Rig {
    content.rigs.by_identifier(&name.parse().unwrap()).unwrap()
}

fn skin<'a>(content: &'a Content, rig: &Rig) -> &'a RgbaImage {
    content.skins.get(rig.skin).unwrap()
}

/// Farthest any bone turns while walking.
fn swing(rig: &Rig) -> f32 {
    let mut state = AnimationState::new(0);
    let walking = AnimationInput {
        speed: 1.0,
        ..Default::default()
    };
    let mut widest = 0.0_f32;
    for _ in 0..300 {
        state.advance(&rig.motion, &walking, 0.02);
        let mut pose = Vec::new();
        rig.pose(&state, 1.0, &mut pose);
        for bone in pose {
            let (_, rotation, _) = bone.to_scale_rotation_translation();
            widest = widest.max(rotation.to_axis_angle().1.to_degrees());
        }
    }
    widest
}

#[test]
fn a_pack_replaces_and_removes_rigs_skins_and_animations() {
    let (base, errors) = load(&["base"]);
    assert!(errors.is_empty(), "{errors:#?}");
    let (over, errors) = load(&["base", "top"]);
    assert!(errors.is_empty(), "{errors:#?}");
    let gone = "base:gone".parse().unwrap();
    assert!(base.rigs.key(&gone).is_some() && over.rigs.key(&gone).is_none());
    assert!(base.skins.key(&gone).is_some() && over.skins.key(&gone).is_none());

    let [before, after] = [&base, &over].map(|c| rig(c, "base:beast"));
    assert_eq!(skin(&base, before).get(5, 5), Rgba::rgb(0x80, 0x40, 0x20));
    let png = skin(&over, after);
    assert_eq!((png.width(), png.get(5, 5)), (64, Rgba::rgb(1, 2, 3)));
    assert!((swing(before) - 10.0).abs() < 0.5, "{}", swing(before));
    assert!((swing(after) - 45.0).abs() < 1.0, "{}", swing(after));

    let [before, after] = [&base, &over].map(|c| rig(c, "base:other"));
    assert_eq!(before.cubes[0].size, (4, 4, 4));
    assert_eq!(after.cubes[0].size, (2, 4, 4));
    assert_eq!(skin(&over, after).get(5, 5), Rgba::rgb(0, 0, 255));
}

#[test]
fn broken_rigs_are_told_and_never_stop_the_game() {
    let (content, errors) = load(&["base", "broken"]);
    let expected = [
        "no_skin.ron: unknown skin `base:nope`",
        "no_animation.ron: unknown animation `base:nope`",
        "odd_skin.ron: skin `broken:odd` is 32×32 px, the rig expects 32×16",
        "no_base.ron: over an unknown rig `base:nope`",
        "misfit.ron: bone `wheel`: not in the rig it is over",
        "typo.ron:2:",
        "wide.ron: bone `body`: the 30×4×4 cube at uv (0, 0) leaves the 32×16 texture",
        "loop.ron: cannot recolor `base:blue`: it is a recolor",
        "tiny.png: skin is 4×4 px",
        "stuck.ron: speeds",
        "ghost.ron: unknown rig `base:nope`",
        "both.ron: an entity has either a `rig`, or a `model` and its `texture`",
    ];
    for message in expected {
        assert!(
            errors.iter().any(|e| e.contains(message)),
            "{message}: {errors:#?}"
        );
    }
    assert_eq!(errors.len(), expected.len(), "{errors:#?}");
    for name in ["broken:no_skin", "broken:odd_skin"] {
        assert_eq!(rig(&content, name).skin, SkinId::MISSING);
    }
    assert_eq!(swing(rig(&content, "broken:no_animation")), 0.0);
    assert!(content.rigs.key(&"broken:wide".parse().unwrap()).is_none());
}

#[test]
fn a_rig_worn_over_another_names_it_and_reaches_farther() {
    let (content, _) = load(&["base"]);
    let [beast, armour] = ["base:beast", "base:armour"].map(|name| rig(&content, name));
    let base = content.rigs.key(&"base:beast".parse().unwrap());
    assert_eq!((beast.over, armour.over), (None, base));
    assert_eq!(armour.bones, beast.bones);
    assert!((swing(armour) - swing(beast)).abs() < 1e-3);
    assert!(armour.reach(false).radius > beast.reach(false).radius);
}

#[test]
fn a_species_names_its_rig_and_outlives_a_broken_one() {
    let (content, _) = load(&["base", "broken"]);
    let entity = |name: &str| content.entities.by_identifier(&name.parse().unwrap());
    let beast = entity("base:beast").unwrap();
    assert_eq!(beast.rig, content.rigs.key(&"base:beast".parse().unwrap()));
    assert!(beast.rig.is_some() && beast.boxes.is_empty());
    let ghost = entity("broken:ghost").unwrap();
    assert!(ghost.rig.is_none());
    assert_eq!(ghost.boxes[0].to, (4, 32, 4), "a box of its size");
    assert!(entity("broken:both").is_none());
}

#[test]
fn visible_faces_of_the_game_models_are_painted() {
    let content = game();
    assert!(!content.rigs.is_empty());
    for (_, id, rig) in content.rigs.iter() {
        assert_ne!(rig.skin, SkinId::MISSING, "{id}");
        let image = skin(&content, rig);
        let scale = image.width() / rig.texture_size().0;
        // An outer layer (hair, sleeves) and a worn picture (amulet) may be clear.
        let picture = |cube: &Cube| rig.over.is_some() && cube.size.2 == 0;
        let full = |cube: &&Cube| cube.inflate == 0.0 && !picture(cube);
        for cube in rig.cubes.iter().filter(full) {
            for face in unfold(cube.uv, cube.size) {
                if face.width == 0 || face.height == 0 {
                    continue;
                }
                let x = (face.x + face.width / 2) * scale;
                let y = (face.y + face.height / 2) * scale;
                let bone = &rig.bones[cube.bone].name;
                let alpha = image.get(x, y).0[3];
                assert_eq!(alpha, 255, "{id}, bone `{bone}` at ({x}, {y})");
            }
        }
    }
}

#[test]
fn feet_stay_near_the_ground() {
    let content = game();
    for (name, speed) in [
        ("strata:cow", 1.2),
        ("strata:cow", 6.0),
        ("strata:zombie", 1.0),
        ("strata:player", 1.3),
        ("strata:player", 4.3),
        ("strata:player", 5.6),
    ] {
        let rig = rig(&content, name);
        let mut state = AnimationState::new(1);
        let input = AnimationInput {
            speed,
            ..Default::default()
        };
        for _ in 0..300 {
            state.advance(&rig.motion, &input, 0.02);
            let mut pose = Vec::new();
            rig.pose(&state, 1.0, &mut pose);
            let heights = rig.quads().flat_map(|quad| {
                let bone = pose[quad.bone];
                quad.corners.map(|(at, _)| bone.transform_point3(at).y)
            });
            let lowest = heights.fold(f32::MAX, f32::min);
            assert!(
                (-0.16..0.16).contains(&lowest),
                "{name} at {speed}: {lowest}"
            );
        }
    }
}

#[test]
fn the_cow_and_the_zombie_have_what_later_milestones_hang_on_them() {
    let content = game();
    let cow = rig(&content, "strata:cow");
    for point in [AttachPoint::Head, AttachPoint::Neck, AttachPoint::Back] {
        assert!(cow.attachment(point).is_some(), "{point:?}");
    }
    let zombie = rig(&content, "strata:zombie");
    for point in [AttachPoint::MainHand, AttachPoint::Head, AttachPoint::Back] {
        assert!(zombie.attachment(point).is_some(), "{point:?}");
    }
}

#[test]
fn the_player_fits_their_body_and_shares_their_skin_with_their_hands() {
    use strata_core::physics::{EYE_HEIGHT, HEIGHT};
    let content = game();
    let [body, hands] = ["strata:player", "strata:player_hands"].map(|name| rig(&content, name));
    assert_eq!(body.skin, hands.skin);
    let head = &body.cubes[body
        .cubes
        .iter()
        .position(|cube| body.bones[cube.bone].name == "head")
        .unwrap()];
    let top = f64::from(head.max.y);
    assert!((HEIGHT - 0.05..=HEIGHT + 0.01).contains(&top), "{top}");
    let eyes = (EYE_HEIGHT - f64::from(head.min.y)) / f64::from(head.max.y - head.min.y);
    assert!((0.5..0.75).contains(&eyes), "eyes at {eyes} of the head");
    for point in [
        AttachPoint::MainHand,
        AttachPoint::OffHand,
        AttachPoint::Head,
        AttachPoint::Neck,
        AttachPoint::Chest,
        AttachPoint::Back,
    ] {
        assert!(body.attachment(point).is_some(), "{point:?}");
    }
    // Each part has its own place on the skin, the same for both.
    let mut places = std::collections::HashSet::new();
    assert!(body.cubes.iter().all(|cube| places.insert(cube.uv)));
    assert!(hands.cubes.iter().all(|cube| places.contains(&cube.uv)));
}

#[test]
fn a_hen_in_the_air_beats_its_wings_away_from_its_body() {
    let content = game();
    let hen = rig(&content, "strata:chicken");
    let falling = AnimationInput {
        stance: strata_core::rig::Stance::Air,
        ..Default::default()
    };
    let mut state = AnimationState::new(0);
    for (name, side) in [("right_wing", 1.0), ("left_wing", -1.0)] {
        let wing = hen.bones.iter().position(|bone| bone.name == name).unwrap();
        let tip = glam::Vec3::new(side * 3.0, 6.0, 0.0) / 16.0;
        let mut widest = 0.0_f32;
        for _ in 0..100 {
            state.advance(&hen.motion, &falling, 0.02);
            let mut pose = Vec::new();
            hen.pose(&state, 1.0, &mut pose);
            let out = pose[wing].transform_point3(tip).x * side * 16.0;
            assert!(out > 2.9, "{name} goes into the body: {out}");
            widest = widest.max(out);
        }
        assert!(widest > 6.0, "{name}: {widest}");
    }
}
