use super::*;
use crate::content::Content;
use std::path::Path;

const BASE: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/../../assets/packs");

fn load(over: Option<&[(&str, &str)]>) -> (Content, Vec<String>) {
    let mut errors = Vec::new();
    let base = PackSet::discover(Path::new(BASE), &mut errors);
    let dir = std::env::temp_dir().join(format!(
        "strata-maker-{}-{}",
        std::process::id(),
        over.map_or(0, <[_]>::len)
    ));
    let mut packs = PackSet::default();
    if let Some(files) = over {
        let manifest = ("pack.ron", "(namespace: \"mod\", version: \"1.0.0\")");
        for (name, text) in files.iter().chain([&manifest]) {
            let path = dir.join("mod").join(name);
            std::fs::create_dir_all(path.parent().unwrap()).unwrap();
            std::fs::write(path, text).unwrap();
        }
        packs = PackSet::named(&dir, &["mod".to_owned()], &mut errors);
    }
    let (content, more) = Content::load(&base, &packs);
    std::fs::remove_dir_all(&dir).ok();
    errors.extend(more);
    (content, errors.iter().map(ToString::to_string).collect())
}

fn id(text: &str) -> Identifier {
    text.parse().unwrap()
}

#[test]
fn every_design_covers_the_whole_model() {
    let (content, errors) = load(None);
    assert!(errors.is_empty(), "{errors:?}");
    let maker = &content.skin_maker;
    let body = content.rigs.by_identifier(&id("strata:player")).unwrap();
    let mut seen = std::collections::HashSet::new();
    for kind in SkinPartKind::ALL {
        for part in maker.parts(kind) {
            let mut design = SkinDesign::default();
            design.parts.insert(kind, part.id.clone());
            assert_eq!(maker.part(&design, kind).unwrap().id, part.id);
            let image = maker.paint(&design);
            assert_eq!(body.skin_factor(&image), Some(1));
            assert_eq!(body.hole_in(&image), None, "{}", part.id);
            seen.insert(image.as_bytes().to_vec());
        }
    }
    let count = |kind| maker.parts(kind).count();
    assert!(count(SkinPartKind::Hair) >= 5 && count(SkinPartKind::Outfit) >= 5);
    // The first of each kind make the same picture.
    let kinds = SkinPartKind::ALL.len();
    assert_eq!(seen.len(), maker.parts.len() - (kinds - 1));
}

#[test]
fn the_same_design_always_paints_the_same_picture() {
    let (first, second) = (load(None).0, load(None).0);
    let design = first.skin_maker.random(&mut Rng::new(7));
    assert_eq!(design, second.skin_maker.random(&mut Rng::new(7)));
    assert_ne!(design, first.skin_maker.random(&mut Rng::new(8)));
    let paint = |content: &Content| content.skin_maker.paint(&design);
    assert_eq!(paint(&first).as_bytes(), paint(&second).as_bytes());
    let text = ron::to_string(&design).unwrap();
    assert_eq!(ron::from_str::<SkinDesign>(&text).unwrap(), design);
    assert!(text.len() < 600, "{} bytes", text.len());
}

#[test]
fn every_colour_changes_the_skin_and_unknown_choices_do_not() {
    let (content, _) = load(None);
    let maker = &content.skin_maker;
    let plain = maker.paint(&SkinDesign::default());
    let areas = maker.areas(&SkinDesign::default());
    assert!(areas.len() >= 7, "{areas:?}");
    for area in &areas {
        assert!(
            (2..=MAX_COLORS).contains(&area.swatches.len()),
            "{}",
            area.id
        );
        let mut design = SkinDesign::default();
        design
            .colors
            .insert(area.id.clone(), HexColor(area.swatches[0]));
        assert_eq!(maker.paint(&design).as_bytes(), plain.as_bytes());
        for extreme in [[0; 4], [255; 4], [200, 30, 90, 255]] {
            design
                .colors
                .insert(area.id.clone(), HexColor(Rgba(extreme)));
            let image = maker.paint(&design);
            assert_ne!(image.as_bytes(), plain.as_bytes(), "{}", area.id);
        }
    }
    let mut design = SkinDesign::default();
    design.parts.insert(SkinPartKind::Hair, id("gone:wig"));
    design.parts.insert(SkinPartKind::Face, id("strata:long"));
    design
        .colors
        .insert(id("gone:tail"), HexColor(Rgba([1; 4])));
    assert_eq!(maker.paint(&design).as_bytes(), plain.as_bytes());
}

#[test]
fn only_the_areas_in_sight_are_offered() {
    let (content, _) = load(None);
    let maker = &content.skin_maker;
    let mut design = SkinDesign::default();
    design
        .parts
        .insert(SkinPartKind::Outfit, id("strata:shirt"));
    let names: Vec<_> = (maker.areas(&design).iter())
        .map(|area| area.id.name().to_owned())
        .collect();
    assert!(names.contains(&"shirt".to_owned()));
    assert!(!names.contains(&"coat".to_owned()), "{names:?}");
}

#[test]
fn a_resource_pack_adds_replaces_and_its_mistakes_are_told() {
    let hat = r##"SkinPart(kind: Hair, order: -1, layers: [Drawing(at: (0, 0), rows: ["x"])], colors: {'x': "#ff0000"})"##;
    let (content, errors) = load(Some(&[
        ("skin_parts/hat.ron", hat),
        (
            "skin_parts/outside.ron",
            r##"SkinPart(kind: Hair, layers: [Drawing(at: (63, 0), rows: ["xx"])], colors: {'x': "#ff0000"})"##,
        ),
        (
            "skin_colors/scales.ron",
            r##"SkinColor(ramp: "nothing", colors: ["#ffffff"])"##,
        ),
        ("remove.ron", r#"{"skin_parts": ["strata:beard"]}"#),
    ]));
    assert_eq!(errors.len(), 2, "{errors:?}");
    assert!(errors[0].contains("outside the skin"), "{errors:?}");
    assert!(errors[1].contains("ramp `nothing`"), "{errors:?}");
    let maker = &content.skin_maker;
    let first = maker.part(&SkinDesign::default(), SkinPartKind::Hair);
    assert_eq!(first.unwrap().id, id("mod:hat"));
    let mut faces = maker.parts(SkinPartKind::Face);
    assert!(faces.all(|part| part.id.name() != "beard"));
}

/// A body with a mistake would leave the player without skin.
#[test]
fn a_broken_part_leaves_the_one_of_the_base_pack() {
    let (content, errors) = load(Some(&[(
        "skin_parts/strata/body.ron",
        r##"SkinPart(kind: Body, layers: [Fill(at: (0, 0), size: (8, 8), ramp: "nothing", pattern: Frame)])"##,
    )]));
    assert_eq!(errors.len(), 1, "{errors:?}");
    let body = content.skin_maker.parts(SkinPartKind::Body).next();
    assert_eq!(body.unwrap().id, id("strata:body"));
}
