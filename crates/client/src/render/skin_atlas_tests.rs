use super::*;
use std::path::Path;
use strata_core::pack::PackSet;
use strata_core::texture::Rgba;

fn skin(width: u32, height: u32) -> Cow<'static, RgbaImage> {
    Cow::Owned(RgbaImage::new(width, height, Rgba([9, 0, 0, 255])))
}

fn game() -> Content {
    let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../assets/packs");
    let packs = PackSet::discover(&dir, &mut Vec::new());
    Content::load(&packs, &PackSet::default()).0
}

/// Corner and size in pixels of each place.
fn rects(atlas: &SkinAtlas<'_>) -> Vec<[u32; 4]> {
    let (width, height) = (atlas.size.0 as f32, atlas.size.1 as f32);
    let sides = [width, height, width, height];
    let pixels = |place: &[f32; 4]| std::array::from_fn(|i| (place[i] * sides[i]) as u32);
    atlas.places.iter().map(pixels).collect()
}

#[test]
fn skins_of_all_sizes_have_places_that_do_not_overlap() {
    let sizes = [
        (16, 16),
        (64, 32),
        (512, 512),
        (64, 64),
        (128, 16),
        (16, 64),
    ];
    let skins = sizes.iter().map(|&(w, h)| skin(w, h)).collect();
    let atlas = SkinAtlas::pack(skins, None, 8192);
    let rects = rects(&atlas);
    assert_eq!(rects.len(), sizes.len() + 1, "and the custom one");
    for (index, &[x, y, w, h]) in rects.iter().enumerate() {
        let expected = sizes.get(index).copied().unwrap_or((512, 512));
        assert_eq!((w, h), expected);
        assert!(x + w <= atlas.size.0 && y + h <= atlas.size.1);
        for &[left, top, width, height] in &rects[..index] {
            let apart = x >= left + width || left >= x + w || y >= top + height || top >= y + h;
            assert!(apart, "{index}");
        }
    }
    let written: Vec<_> = atlas.pictures.iter().map(|(_, corner)| *corner).collect();
    let corners: Vec<_> = rects.iter().map(|r| (r[0], r[1])).collect();
    assert_eq!(written, corners[..sizes.len()]);
}

#[test]
fn too_many_large_skins_are_made_smaller_but_the_player_s() {
    let mut skins = vec![skin(16, 16), skin(512, 512)];
    skins.extend((0..300).map(|_| skin(512, 512)));
    skins.push(skin(64, 64));
    let atlas = SkinAtlas::pack(skins, Some(SkinId(1)), 16_384.min(MAX_SIDE));
    let bytes = u64::from(atlas.size.0) * u64::from(atlas.size.1) * 4;
    assert!(bytes <= 64 << 20, "{bytes}");
    let rects = rects(&atlas);
    assert_eq!(rects[0][2..], [16, 16]);
    assert_eq!(rects[1][2..], [512, 512]);
    assert!(
        rects[2..302]
            .iter()
            .all(|r| r[2..] == [128, 128] || r[2..] == [256, 256])
    );
    assert_eq!(rects[302][2..], [64, 64], "already small");
    assert_eq!(atlas.pictures.len(), 303);
    for ((image, _), rect) in atlas.pictures.iter().zip(&rects) {
        assert_eq!([image.width(), image.height()], rect[2..]);
    }
}

#[test]
fn a_skin_that_cannot_fit_shows_the_missing_one() {
    let atlas = SkinAtlas::pack(vec![skin(16, 16), skin(511, 511), skin(64, 64)], None, 600);
    assert_eq!(atlas.places[1], atlas.places[0]);
    assert_ne!(atlas.places[2], atlas.places[0]);
}

#[test]
fn fine_skins_follow_the_texture_setting_and_the_player_s_stays() {
    let mut content = game();
    let id = |name: &str| content.skins.key(&name.parse().unwrap()).unwrap();
    let (player, cow) = (id("strata:player"), id("strata:cow"));
    let base = size_of(content.skins.get(cow).unwrap());
    let double = RgbaImage::new(base.0 * 2, base.1 * 2, Rgba([1; 4]));
    // The coat of a cow no rig names.
    let coat = content
        .skins
        .insert("t:coat".parse().unwrap(), double.clone());
    *content.skins.get_mut(cow).unwrap() = double;
    let side = |max: u32, id: SkinId| {
        let atlas = SkinAtlas::new(&content, max, 8192);
        let rect = rects(&atlas)[usize::from(id.0)];
        (rect[2], rect[3])
    };
    let coat = coat.unwrap();
    assert_eq!(side(0, cow), (base.0 * 2, base.1 * 2));
    assert_eq!(side(32, coat), (base.0 * 2, base.1 * 2));
    assert_eq!((side(16, cow), side(16, coat)), (base, base));
    assert_eq!(side(16, player), (64, 64));
}

#[test]
fn a_custom_skin_has_room_up_to_the_largest_of_the_packs() {
    let atlas = SkinAtlas::pack(vec![skin(16, 16)], None, 8192);
    let place = atlas.custom.place_of(&skin(64, 64)).unwrap();
    let whole = atlas.places[1];
    assert_eq!(place[..2], whole[..2]);
    assert_eq!(place[2] * 8.0, whole[2]);
    assert!(atlas.custom.place_of(&skin(1024, 16)).is_none());
}
