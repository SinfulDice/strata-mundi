mod kinds;

use super::*;
use crate::settings::Settings;
use strata_core::pack::PackSet;
use strata_core::rng::Rng;
use strata_core::texture::Rgba;

fn game() -> Content {
    game_with(&PackSet::default())
}

fn game_with(resources: &PackSet) -> Content {
    let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../assets/packs");
    let packs = PackSet::discover(&dir, &mut Vec::new());
    Content::load(&packs, resources).0
}

/// An empty folder, removed at the end.
struct Folder(PathBuf);

impl Folder {
    fn new(name: &str) -> Self {
        let dir = std::env::temp_dir().join(format!("strata-skins-{name}-{}", std::process::id()));
        std::fs::remove_dir_all(&dir).ok();
        std::fs::create_dir_all(&dir).unwrap();
        Self(dir)
    }

    fn put(&self, name: &str, bytes: &[u8]) {
        std::fs::write(self.0.join(name), bytes).unwrap();
    }
}

impl Drop for Folder {
    fn drop(&mut self) {
        std::fs::remove_dir_all(&self.0).ok();
    }
}

fn enlarged(image: &RgbaImage, factor: u32) -> RgbaImage {
    let size = (image.width() * factor, image.height() * factor);
    let mut large = RgbaImage::new(size.0, size.1, Rgba([0; 4]));
    for y in 0..size.1 {
        for x in 0..size.0 {
            large.set(x, y, image.get(x / factor, y / factor));
        }
    }
    large
}

fn png(image: &RgbaImage) -> Vec<u8> {
    crate::screenshot::encode_png(image).unwrap()
}

/// The CRC of a PNG chunk, so that a lie in a header is well formed.
fn crc(bytes: &[u8]) -> u32 {
    !bytes.iter().fold(u32::MAX, |crc, byte| {
        (0..8).fold(crc ^ u32::from(*byte), |crc, _| {
            (crc >> 1) ^ (0xEDB8_8320 * (crc & 1))
        })
    })
}

/// `png` claiming another size.
fn lying(png: &[u8], width: u32, height: u32) -> Vec<u8> {
    let mut bytes = png.to_vec();
    bytes[16..20].copy_from_slice(&width.to_be_bytes());
    bytes[20..24].copy_from_slice(&height.to_be_bytes());
    let sum = crc(&bytes[12..29]);
    bytes[29..33].copy_from_slice(&sum.to_be_bytes());
    bytes
}

#[test]
fn good_pictures_are_worn_up_to_the_largest() {
    let (content, folder) = (game(), Folder::new("good"));
    let rig = body_rig(&content).unwrap();
    let skins = SkinFolder::new(folder.0.clone());
    let look = content.skin_maker.paint(&SkinDesign::default());
    for factor in [1, 2, 3, 8] {
        let image = enlarged(&look, factor);
        folder.put("me.png", &png(&image));
        assert_eq!(
            skins.read("me.png", rig).unwrap().as_bytes(),
            image.as_bytes()
        );
    }
    // Without transparency at all, as some programs write.
    let mut bytes = Vec::new();
    let mut encoder = png::Encoder::new(&mut bytes, 64, 64);
    encoder.set_color(png::ColorType::Grayscale);
    let mut writer = encoder.write_header().unwrap();
    writer.write_image_data(&[90; 64 * 64]).unwrap();
    writer.finish().unwrap();
    folder.put("GREY.PNG", &bytes);
    assert!(skins.read("GREY.PNG", rig).is_ok());
    folder.put("notes.txt", b"hello");
    std::fs::create_dir(folder.0.join("folder.png")).unwrap();
    assert_eq!(skins.list(), ["GREY.PNG", "me.png"]);
}

#[test]
fn bad_pictures_are_refused_with_the_reason() {
    let (content, folder) = (game(), Folder::new("bad"));
    let rig = body_rig(&content).unwrap();
    let look = content.skin_maker.paint(&SkinDesign::default());
    let good = png(&look);
    let mut holed = look.clone();
    holed.set(9, 10, Rgba([200, 0, 0, 90]));
    let size = |w, h| png(&RgbaImage::new(w, h, Rgba([9, 9, 9, 255])));
    let mut heavy = good.clone();
    heavy.resize(5 << 20, 0);
    let mut damaged = good.clone();
    let middle = damaged.len() / 2;
    damaged[middle..middle + 8].fill(0x55);
    let cases: [(&str, Vec<u8>, SkinError); 14] = [
        ("empty", Vec::new(), SkinError::NotPng),
        ("text", b"GIF89a, or a text".to_vec(), SkinError::NotPng),
        ("signature", good[..8].to_vec(), SkinError::Broken),
        ("header", good[..20].to_vec(), SkinError::Broken),
        ("cut", good[..good.len() / 2].to_vec(), SkinError::Broken),
        ("damaged", damaged, SkinError::Broken),
        ("heavy", heavy, SkinError::TooHeavy),
        ("old", size(64, 32), SkinError::Size((64, 32))),
        ("odd", size(100, 100), SkinError::Size((100, 100))),
        ("large", size(1024, 1024), SkinError::Size((1024, 1024))),
        (
            "huge",
            lying(&good, 60_000, 60_000),
            SkinError::Size((60_000, 60_000)),
        ),
        (
            "endless",
            lying(&good, 0x4000_0040, 0x4000_0040),
            SkinError::Size((0x4000_0040, 0x4000_0040)),
        ),
        // Says 512, holds 64: the pixels run out.
        ("liar", lying(&good, 512, 512), SkinError::Broken),
        ("holed", png(&holed), SkinError::Hole((9, 10))),
    ];
    let skins = SkinFolder::new(folder.0.clone());
    for (name, bytes, expected) in cases {
        folder.put(name, &bytes);
        assert_eq!(skins.read(name, rig).err(), Some(expected), "{name}");
    }
    std::fs::write(folder.0.parent().unwrap().join("outside.png"), &good).unwrap();
    for name in [
        "gone.png",
        "",
        ".",
        "..",
        "../outside.png",
        "/dev/zero",
        "a/b.png",
    ] {
        assert_eq!(
            skins.read(name, rig).err(),
            Some(SkinError::Unreadable),
            "{name}"
        );
    }
    std::fs::remove_file(folder.0.parent().unwrap().join("outside.png")).ok();
}

#[test]
fn a_file_gone_since_last_time_gives_the_default_skin_and_the_choice_stays() {
    let (content, folder) = (game(), Folder::new("gone"));
    let path = folder.0.join("config/settings.toml");
    let look = content.skin_maker.random(&mut Rng::new(3));
    folder.put("me.png", &png(&content.skin_maker.paint(&look)));
    let skin = SkinSettings {
        worn: SkinChoice::File,
        file: "me.png".into(),
        design: look,
    };
    let settings = Settings {
        skin,
        ..Settings::default()
    };
    settings.save(&path);
    let (loaded, _) = Settings::load(&path);
    assert_eq!(loaded, settings);
    let mut wardrobe = Wardrobe::new(folder.0.clone());
    wardrobe.put_on(&loaded.skin, &content);
    assert!(wardrobe.worn().is_some() && wardrobe.note.is_none());
    std::fs::remove_file(folder.0.join("me.png")).unwrap();
    wardrobe.put_on(&loaded.skin, &content);
    assert!(wardrobe.worn().is_some(), "kept as it was read");
    wardrobe.forget_file();
    wardrobe.put_on(&loaded.skin, &content);
    assert!(wardrobe.worn().is_none());
    let refused = SkinNote::Refused("me.png".into(), SkinError::Unreadable);
    assert_eq!(wardrobe.note, Some(refused));
    assert_eq!(Settings::load(&path).0.skin, settings.skin);
}

#[test]
fn what_is_exported_can_be_worn_and_replaces_nothing() {
    let (content, folder) = (game(), Folder::new("export"));
    let font = strata_core::font::FontSource::load(
        &PackSet::discover(
            &Path::new(env!("CARGO_MANIFEST_DIR")).join("../../assets/packs"),
            &mut Vec::new(),
        ),
        "pixel",
        &mut Vec::new(),
    );
    let mut wardrobe = Wardrobe::new(folder.0.join("made/on/demand"));
    let design = content.skin_maker.random(&mut Rng::new(5));
    wardrobe.export(&design, &content);
    wardrobe.export(&SkinDesign::default(), &content);
    for _ in 0..2 {
        wardrobe.export_template(&content, &font.as_ref().unwrap().font(1), &str::to_owned);
    }
    let names = ["skin-2.png", "skin.png", "template-2.png", "template.png"];
    assert_eq!(wardrobe.files, names);
    let made = wardrobe.made(&design, &content).unwrap();
    let read = wardrobe.try_on("skin.png", &content).unwrap();
    assert_eq!(read.as_bytes(), made.as_bytes());
    assert!(wardrobe.try_on("template.png", &content).is_some());
    assert!(wardrobe.folder().join("guide/guide.png").is_file());
}

#[test]
fn a_pack_without_a_body_leaves_nobody_invisible() {
    let folder = Folder::new("bodiless");
    let pack = folder.0.join("packs/bad");
    std::fs::create_dir_all(&pack).unwrap();
    let manifest = "(namespace: \"bad\", version: \"1.0.0\")";
    std::fs::write(pack.join("pack.ron"), manifest).unwrap();
    let remove = "{\"skin_parts\": [\"strata:body\"]}";
    std::fs::write(pack.join("remove.ron"), remove).unwrap();
    let packs = PackSet::named(&folder.0.join("packs"), &["bad".into()], &mut Vec::new());
    let content = game_with(&packs);
    let mut wardrobe = Wardrobe::new(folder.0.join("skins"));
    let chosen = SkinSettings {
        worn: SkinChoice::Made,
        ..SkinSettings::default()
    };
    wardrobe.put_on(&chosen, &content);
    assert!(wardrobe.worn().is_none(), "the skin of the packs");
    assert_eq!(wardrobe.note, Some(SkinNote::Incomplete));
    assert!(wardrobe.made(&chosen.design, &content).is_none());
    wardrobe.export(&chosen.design, &content);
    assert!(wardrobe.files.is_empty());
    wardrobe.put_on(&chosen, &game());
    assert!(wardrobe.worn().is_some() && wardrobe.note.is_none());
}

#[test]
fn a_file_painted_over_shows_once_chosen_again() {
    let (content, folder) = (game(), Folder::new("again"));
    let paint = |seed| {
        content
            .skin_maker
            .paint(&content.skin_maker.random(&mut Rng::new(seed)))
    };
    let (first, second) = (paint(1), paint(2));
    let skin = SkinSettings {
        worn: SkinChoice::File,
        file: "me.png".into(),
        ..SkinSettings::default()
    };
    let mut wardrobe = Wardrobe::new(folder.0.clone());
    let mut worn = |choose: bool| {
        if choose {
            wardrobe.try_on("me.png", &content);
            wardrobe.try_on("gone.png", &content);
        }
        wardrobe.put_on(&skin, &content);
        wardrobe.worn().map(|image| image.as_bytes().to_vec())
    };
    folder.put("me.png", &png(&first));
    assert_eq!(worn(false).unwrap(), first.as_bytes());
    folder.put("me.png", &png(&second));
    assert_eq!(worn(false).unwrap(), first.as_bytes());
    assert_eq!(worn(true).unwrap(), second.as_bytes());
}

#[test]
fn a_crowded_folder_lists_the_first_names() {
    let folder = Folder::new("crowded");
    for n in (0..520).rev() {
        folder.put(&format!("{n:03}.png"), b"");
    }
    let names = SkinFolder::new(folder.0.clone()).list();
    assert_eq!(names.len(), 500);
    let expected = (0..500).map(|n| format!("{n:03}.png"));
    assert!(names.into_iter().eq(expected));
}
