use super::*;
use crate::content::Content;
use crate::font::FontSource;
use crate::pack::PackSet;
use std::path::Path;

fn game() -> (Content, Font) {
    let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../assets/packs");
    let packs = PackSet::discover(&dir, &mut Vec::new());
    let font = FontSource::load(&packs, "pixel", &mut Vec::new()).unwrap();
    (Content::load(&packs, &PackSet::default()).0, font.font(1))
}

fn player(content: &Content) -> &Rig {
    let id = "strata:player".parse().unwrap();
    content.rigs.by_identifier(&id).unwrap()
}

#[test]
fn the_template_is_a_skin_without_holes() {
    let (content, font) = game();
    let rig = player(&content);
    let template = rig.skin_template();
    assert_eq!(rig.skin_factor(&template), Some(1));
    assert_eq!(rig.hole_in(&template), None);
    assert_eq!(template.get(44, 12).0[3], 0, "the second layer is open");
    let guide = rig.skin_guide(&font, &|key| key.replace("skin-", ""));
    assert_eq!((guide.width(), guide.height()), (1024, 1024));
    let ink = guide.as_bytes().chunks(4).filter(|p| **p == INK.0).count();
    assert!(ink > 2000, "{ink} pixels of text");
}

#[test]
fn only_holes_in_the_first_layer_count_at_any_size() {
    let (content, _) = game();
    let rig = player(&content);
    for factor in [1, 8] {
        let small = rig.skin_template();
        let mut skin = RgbaImage::new(64 * factor, 64 * factor, Rgba([0; 4]));
        for y in 0..skin.height() {
            for x in 0..skin.width() {
                skin.set(x, y, small.get(x / factor, y / factor));
            }
        }
        // Between the faces, then in the second layer of the head.
        skin.set(2 * factor, 2 * factor, Rgba([0; 4]));
        skin.set(32 * factor, 8 * factor, Rgba([0; 4]));
        assert_eq!(rig.hole_in(&skin), None);
        skin.set(9 * factor, 40 * factor, Rgba([0; 4]));
        skin.set(10 * factor, 9 * factor, Rgba([9, 9, 9, 100]));
        assert_eq!(rig.hole_in(&skin), Some((10 * factor, 9 * factor)));
    }
}
