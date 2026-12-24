//! Pictures as other programs write them, and links to them.

use super::*;

/// Pixels all different, opaque.
fn gradient() -> RgbaImage {
    let mut image = RgbaImage::new(64, 64, Rgba([0; 4]));
    for (x, y) in (0..64 * 64).map(|n| (n % 64, n / 64)) {
        image.set(x, y, Rgba([x as u8 * 4, y as u8 * 4, 90, 255]));
    }
    image
}

/// A picture of 64 × 64 pixels as another program writes it.
fn encoded(set: impl FnOnce(&mut png::Encoder<&mut Vec<u8>>), frames: &[Vec<u8>]) -> Vec<u8> {
    let mut bytes = Vec::new();
    let mut encoder = png::Encoder::new(&mut bytes, 64, 64);
    set(&mut encoder);
    let mut writer = encoder.write_header().unwrap();
    for frame in frames {
        writer.write_image_data(frame).unwrap();
    }
    writer.finish().unwrap();
    bytes
}

/// `image` in the seven passes of Adam7, stored without compression.
fn interlaced(image: &RgbaImage) -> Vec<u8> {
    let passes = [
        (0, 0, 8, 8),
        (4, 0, 8, 8),
        (0, 4, 4, 8),
        (2, 0, 4, 4),
        (0, 2, 2, 4),
        (1, 0, 2, 2),
        (0, 1, 1, 2),
    ];
    let mut raw = Vec::new();
    for (x0, y0, dx, dy) in passes {
        for y in (y0..64).step_by(dy) {
            raw.push(0);
            raw.extend((x0..64).step_by(dx).flat_map(|x| image.get(x, y).0));
        }
    }
    let (a, b) = raw.iter().fold((1u32, 0u32), |(a, b), byte| {
        let a = (a + u32::from(*byte)) % 65_521;
        (a, (b + a) % 65_521)
    });
    let length = u16::try_from(raw.len()).unwrap();
    let mut data = vec![0x78, 0x01, 1];
    data.extend(length.to_le_bytes());
    data.extend((!length).to_le_bytes());
    data.extend(raw);
    data.extend((b << 16 | a).to_be_bytes());
    let header = [0, 0, 0, 64, 0, 0, 0, 64, 8, 6, 0, 0, 1];
    let mut bytes = b"\x89PNG\r\n\x1a\n".to_vec();
    for (name, data) in [(b"IHDR", &header[..]), (b"IDAT", &data), (b"IEND", &[])] {
        let named = [&name[..], data].concat();
        bytes.extend(u32::try_from(data.len()).unwrap().to_be_bytes());
        bytes.extend(&named);
        bytes.extend(crc(&named).to_be_bytes());
    }
    bytes
}

#[test]
fn the_other_kinds_of_png_are_read_too() {
    let (content, folder) = (game(), Folder::new("kinds"));
    let rig = body_rig(&content).unwrap();
    let skins = SkinFolder::new(folder.0.clone());
    let image = gradient();
    let deep: Vec<u8> = image.as_bytes().iter().flat_map(|c| [*c, 7]).collect();
    let checks: Vec<u8> = (0..64 * 64).map(|n| (n % 64 + n / 64) as u8 % 2).collect();
    let mut checked = RgbaImage::new(64, 64, Rgba([200, 30, 40, 255]));
    for (x, y) in (0..64 * 64).map(|n| (n % 64, n / 64)) {
        if (x + y) % 2 == 1 {
            checked.set(x, y, Rgba([10, 220, 30, 255]));
        }
    }
    let palette = encoded(
        |encoder| {
            encoder.set_color(png::ColorType::Indexed);
            encoder.set_palette(vec![200, 30, 40, 10, 220, 30]);
        },
        std::slice::from_ref(&checks),
    );
    let holed = encoded(
        |encoder| {
            encoder.set_color(png::ColorType::Indexed);
            encoder.set_palette(vec![200, 30, 40, 10, 220, 30]);
            encoder.set_trns(vec![255, 0]);
        },
        &[checks],
    );
    let deep = encoded(
        |encoder| {
            encoder.set_color(png::ColorType::Rgba);
            encoder.set_depth(png::BitDepth::Sixteen);
        },
        &[deep],
    );
    // Only its first image is worn.
    let animated = encoded(
        |encoder| {
            encoder.set_color(png::ColorType::Rgba);
            encoder.set_animated(2, 0).unwrap();
        },
        &[image.as_bytes().to_vec(), vec![255; 64 * 64 * 4]],
    );
    let cases = [
        ("palette", palette, &checked),
        ("16 bits", deep, &image),
        ("interlaced", interlaced(&image), &image),
        ("animated", animated, &image),
    ];
    for (name, bytes, expected) in cases {
        folder.put(name, &bytes);
        let read = skins.read(name, rig).map_err(|error| (name, error));
        assert_eq!(read.unwrap().as_bytes(), expected.as_bytes(), "{name}");
    }
    folder.put("holed", &holed);
    let refused = skins.read("holed", rig).err();
    assert!(matches!(refused, Some(SkinError::Hole(_))), "{refused:?}");
}

#[cfg(unix)]
#[test]
fn links_are_followed_to_pictures_and_nowhere_else() {
    use std::os::unix::fs::symlink;
    let (content, folder) = (game(), Folder::new("links"));
    let rig = body_rig(&content).unwrap();
    std::fs::create_dir(folder.0.join("skins")).unwrap();
    folder.put("elsewhere.png", &png(&gradient()));
    let link = |to: &str, name: &str| symlink(to, folder.0.join("skins").join(name)).unwrap();
    link("../elsewhere.png", "good.png");
    link("gone.png", "dead.png");
    link("loop.png", "loop.png");
    link("/dev/zero", "endless.png");
    link("..", "folder.png");
    let skins = SkinFolder::new(folder.0.join("skins"));
    assert_eq!(skins.list(), ["good.png"]);
    assert!(skins.read("good.png", rig).is_ok());
    for name in ["dead.png", "loop.png", "endless.png", "folder.png"] {
        let refused = skins.read(name, rig).err();
        assert_eq!(refused, Some(SkinError::Unreadable), "{name}");
    }
}
