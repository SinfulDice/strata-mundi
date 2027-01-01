use super::*;
use crate::content::Content;
use crate::rig::{AnimationInput, AnimationState, AttachPoint, Stance};
use glam::{Affine3A, Vec3};
use std::path::Path;

fn load() -> (Content, Vec<PackError>) {
    let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../assets/packs");
    let packs = PackSet::discover(&dir, &mut Vec::new());
    Content::load(&packs, &PackSet::default())
}

fn rig(content: &Content, name: &str) -> RigId {
    content.rigs.key(&name.parse().unwrap()).unwrap()
}

fn names(content: &Content, worn: &[&str], over: &str) -> Vec<String> {
    let worn: Vec<_> = (worn.iter())
        .map(|name| {
            let id = content.items.key(&name.parse().unwrap()).unwrap();
            (content.items.get(id).unwrap().equip.unwrap(), id.into())
        })
        .collect();
    let layers = content.worn_looks.over(&worn, rig(content, over));
    layers
        .map(|(layer, _)| layer.rig.name().to_owned())
        .collect()
}

/// Rings are too small to be seen.
#[test]
fn everything_worn_in_the_pack_shows_on_the_player_but_rings() {
    let (content, errors) = load();
    assert!(errors.is_empty(), "{errors:?}");
    let (body, hands) = (
        rig(&content, "strata:player"),
        rig(&content, "strata:player_hands"),
    );
    for (id, name, item) in content.items.iter() {
        let Some(slot) = item.equip.filter(|slot| *slot != EquipSlot::Ring) else {
            continue;
        };
        if content.head_model(id).is_some() {
            continue;
        }
        let worn = [(slot, id.into())];
        let shows = |over| content.worn_looks.over(&worn, over).count();
        assert!(shows(body) > 0, "{name} has no look: add it to worn_looks/");
        let sleeves = slot == EquipSlot::Chest && name.name() != "waistcoat";
        assert_eq!(shows(hands) > 0, sleeves, "{name}: sleeves in the own view");
    }
}

#[test]
fn a_cloak_goes_under_a_backpack_and_straps_under_a_breastplate() {
    let content = load().0;
    let shown = |worn: &[&str]| names(&content, worn, "strata:player");
    let (cloak, pack) = ("strata:wool_cloak", "strata:iron_backpack");
    assert_eq!(shown(&[cloak]), ["cloak_collar", "cloak"]);
    assert_eq!(
        shown(&[cloak, pack]),
        ["cloak_collar", "backpack_straps", "backpack"]
    );
    let plate = "strata:gold_plate_chestplate";
    assert_eq!(shown(&[plate, pack]), ["plate_chest", "backpack"]);
    assert_eq!(
        names(&content, &[plate], "strata:player_hands"),
        ["plate_sleeves"]
    );
    assert!(shown(&["strata:ring_of_vitality"]).is_empty());
}

#[test]
fn wrong_looks_say_what_is_wrong() {
    let content = load().0;
    let models = Models {
        items: &content.items,
        rigs: &content.rigs,
        skins: &content.skins,
    };
    let look = |skin: &str| WornLookDef {
        skin: Some(skin.parse().unwrap()),
        ..WornLookDef::default()
    };
    let error = |skin: &str, rig: &str| {
        let layer = look(skin).layer(&rig.parse().unwrap(), &models);
        layer.map(|_| ()).unwrap_err()
    };
    let armor = "strata:cloth_armor";
    assert!(error(armor, "strata:nope").contains("unknown rig"));
    assert!(error(armor, "strata:cow").contains("not worn `over`"));
    assert!(error("strata:nope", "strata:light_chest").contains("unknown skin"));
    assert!(error("strata:belt", "strata:light_chest").contains("does not fit"));
}

/// Plays `input` for a while and calls `check` with the pose of each image.
fn play(rig: &Rig, inputs: &[AnimationInput], mut check: impl FnMut(&[Affine3A])) {
    let mut state = AnimationState::new(3);
    let mut pose = Vec::new();
    for input in inputs {
        for _ in 0..120 {
            state.advance(&rig.motion, input, 1.0 / 60.0);
            pose.clear();
            rig.pose(&state, 1.0, &mut pose);
            check(&pose);
        }
    }
}

/// Points of the inner face of the cloth, over all its cubes.
fn lining(cloak: &Rig, pose: &[Affine3A]) -> Vec<Vec3> {
    let points = cloak.cubes.iter().flat_map(|cube| {
        let (min, max) = cube.bounds();
        (0..=8).flat_map(move |down| {
            let y = min.y + (max.y - min.y) * down as f32 / 8.0;
            let across = [0.1, 0.3, 0.5, 0.7, 0.9].map(|part| min.x + (max.x - min.x) * part);
            across.map(|x| (cube.bone, Vec3::new(x, y, min.z)))
        })
    });
    points
        .map(|(bone, point)| pose[bone].transform_point3(point))
        .collect()
}

#[test]
fn a_cloak_trails_behind_the_legs_even_in_boots() {
    let content = load().0;
    let body = content.rigs.get(rig(&content, "strata:player")).unwrap();
    let cloak = content.rigs.get(rig(&content, "strata:cloak")).unwrap();
    let boots = content
        .rigs
        .get(rig(&content, "strata:plate_boots"))
        .unwrap();
    let legs = boots.cubes.iter().chain(&body.cubes);
    let legs: Vec<_> = legs
        .filter(|cube| body.bones[cube.bone].name.ends_with("_leg"))
        .collect();
    let walk = |speed, sneaking| AnimationInput {
        speed,
        sneaking,
        ..AnimationInput::default()
    };
    let stance = |stance, speed| AnimationInput {
        stance,
        speed,
        rise: speed,
        ..AnimationInput::default()
    };
    let mut moves: Vec<_> = (0..=14)
        .map(|step| walk(step as f32 * 0.5, false))
        .collect();
    moves.extend([walk(-4.3, false), walk(1.3, true), walk(0.0, true)]);
    moves.extend([
        stance(Stance::Air, 4.0),
        stance(Stance::Swim, 2.0),
        stance(Stance::Climb, 2.0),
        stance(Stance::Air, 0.0),
    ]);
    let mut widest = 0.0_f32;
    play(body, &moves, |pose| {
        let points = lining(cloak, pose);
        for cube in &legs {
            let back = pose[cube.bone].inverse();
            let (min, max) = cube.bounds();
            for point in &points {
                let at = back.transform_point3(*point);
                let inside = at.cmpgt(min).all() && at.cmplt(max).all();
                assert!(!inside, "the cloak goes through a leg at {point}");
            }
        }
        let far = |point: &Vec3| point.with_y(0.0).length();
        widest = points.iter().map(far).fold(widest, f32::max);
    });
    assert!(widest < 1.6, "{widest} blocks behind");
    // Sitting, it stays over the seat and does not cross the back of the chair.
    let seat = body.attachment(AttachPoint::Seat).unwrap();
    let seat = seat.local.translation.y;
    let mut seated = Vec::new();
    play(body, &[stance(Stance::Rest, 0.0)], |pose| {
        seated = lining(cloak, pose);
    });
    for point in seated {
        assert!(point.y > seat - 0.03 && point.z < 0.3, "{point}");
    }
}

#[test]
fn someone_sitting_rests_on_the_seat_and_not_in_it() {
    let content = load().0;
    let body = content.rigs.get(rig(&content, "strata:player")).unwrap();
    let seat = body.attachment(AttachPoint::Seat).unwrap();
    let seat = seat.local.translation.y;
    let sitting = AnimationInput {
        stance: Stance::Rest,
        ..AnimationInput::default()
    };
    let mut pose = Vec::new();
    play(body, &[sitting], |last| pose = last.to_vec());
    let legs = body.cubes.iter();
    let legs = legs.filter(|cube| body.bones[cube.bone].name.ends_with("_leg"));
    for cube in legs {
        let (min, max) = cube.bounds();
        for corner in 0..8 {
            let pick = |axis: usize| if corner >> axis & 1 == 0 { min } else { max }[axis];
            let point = Vec3::new(pick(0), pick(1), pick(2));
            let point = pose[cube.bone].transform_point3(point);
            assert!(point.y > seat - 0.005, "{point} under {seat}");
        }
    }
}

/// Models of `worn_looks/clothes.ron`, with those they are never worn with.
const CLOTHES: [(&str, &[&str]); 4] = [
    (
        "helmet",
        &[
            "straw_hat",
            "top_hat",
            "pointed_hat",
            "flower_crown",
            "chef_toque",
            "pompom_beanie",
        ],
    ),
    ("chest", &["wool_sweater", "waistcoat"]),
    ("legs", &["overalls", "pleated_skirt"]),
    ("boots", &["bunny_slippers"]),
];

/// The outsides of two models drawn with the same bones, on the same plane and over each
/// other, would flicker.
#[test]
fn nothing_worn_together_shares_a_plane() {
    let content = load().0;
    let base = rig(&content, "strata:player");
    let clothes: Vec<&str> = CLOTHES
        .iter()
        .flat_map(|(_, names)| *names)
        .copied()
        .collect();
    let sets: [&[&str]; 6] = [
        &["light_helmet", "light_chest", "light_legs", "light_boots"],
        &["mail_helmet", "mail_chest", "mail_legs", "mail_boots"],
        &["plate_helmet", "plate_chest", "plate_legs", "plate_boots"],
        &clothes,
        &["crampons", "backpack", "backpack_straps", "amulet"],
        &["cloak_collar", "cloak", "vial_belt"],
    ];
    let mut cubes = Vec::new();
    for name in ["player"].iter().chain(sets.iter().copied().flatten()) {
        let worn = content.rigs.get(rig(&content, &format!("strata:{name}")));
        let worn = worn.unwrap();
        assert!(*name == "player" || worn.over == Some(base), "{name}");
        cubes.extend(worn.cubes.iter().map(|cube| (*name, cube)));
    }
    let slot = |name: &str| {
        let clothes = CLOTHES.iter().find(|(_, names)| names.contains(&name));
        clothes.map_or_else(
            || name.rsplit('_').next().unwrap_or(name).to_owned(),
            |c| c.0.into(),
        )
    };
    let set_of = |name: &str| sets.iter().position(|set| set.contains(&name));
    let mut touching = Vec::new();
    for (index, (name, cube)) in cubes.iter().enumerate() {
        for (other, under) in &cubes[..index] {
            let (a, b) = (set_of(name), set_of(other));
            // Two pieces of one slot are never worn together.
            let garments = a < Some(4) && b < Some(4) && a.is_some() && b.is_some();
            let apart = garments && name != other;
            if apart && slot(name) == slot(other) || cube.bone != under.bone {
                continue;
            }
            let ((min, max), (low, high)) = (cube.bounds(), under.bounds());
            for axis in 0..3 {
                let overlap = |axis: usize| {
                    max[axis].min(high[axis]) - min[axis].max(low[axis]) > 0.01 / 17.2
                };
                if !overlap((axis + 1) % 3) || !overlap((axis + 2) % 3) {
                    continue;
                }
                for (side, beside) in [(min, low), (max, high)] {
                    let gap = (side[axis] - beside[axis]).abs() * 17.2;
                    if gap < 0.015 {
                        touching.push(format!("{name} and {other}: {side} {beside}"));
                    }
                }
            }
        }
    }
    assert!(touching.is_empty(), "{touching:#?}");
}
