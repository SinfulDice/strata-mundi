use super::*;
use std::path::Path;
use strata_core::font::FontSource;
use strata_core::pack::PackSet;

fn font() -> Font {
    let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../assets/packs");
    let packs = PackSet::discover(&dir, &mut Vec::new());
    let font = FontSource::load(&packs, "pixel", &mut Vec::new());
    font.unwrap().font(1)
}

fn text(lines: [&str; SIGN_LINES]) -> SignText {
    SignText(lines.map(String::from))
}

#[test]
fn the_longest_text_stays_on_the_board() {
    let font = font();
    let widest = "W".repeat(strata_core::sign_text::SIGN_LINE_LENGTH);
    let drawn = strokes(&font, &text([&widest; SIGN_LINES]));
    assert!(!drawn.is_empty());
    for stroke in &drawn {
        assert!(stroke.min[0] >= -WIDTH / 2.0 - 1e-4 && stroke.max[0] <= WIDTH / 2.0 + 1e-4);
        assert!(stroke.min[1] >= -HEIGHT / 2.0 - 1e-4 && stroke.max[1] <= HEIGHT / 2.0 + 1e-4);
    }
    assert!(
        drawn.len() < 12 * widest.len() * SIGN_LINES,
        "{}",
        drawn.len()
    );
}

#[test]
fn four_lines_are_centred_inside_the_frame_of_the_board() {
    let drawn = strokes(&font(), &text(["Hgj"; SIGN_LINES]));
    let low = drawn.iter().map(|s| s.min[1]).fold(f32::MAX, f32::min);
    let high = drawn.iter().map(|s| s.max[1]).fold(f32::MIN, f32::max);
    let pixel = HEIGHT / 44.0;
    assert!((low + high).abs() <= pixel * 1.01, "{low} {high}");
    assert!(high < 3.5 / 16.0, "the board is 9 high, its frame 1 wide");
}

#[test]
fn rectangles_cover_each_glyph_exactly() {
    let font = font();
    for ch in "AgéW8#".chars() {
        let glyph = font.glyph(ch);
        let inked = (0..font.line_height)
            .flat_map(|y| (0..glyph.width).map(move |x| (x, y)))
            .filter(|&(x, y)| font.atlas.get(glyph.x + x, glyph.y + y).0[3] > 127)
            .count() as u32;
        let covered: u32 = ink(&font, (glyph.x, glyph.y), glyph.width)
            .iter()
            .map(|[_, _, w, h]| w * h)
            .sum();
        assert_eq!(covered, inked, "{ch}");
    }
}

#[test]
fn markup_is_written_character_by_character() {
    let font = font();
    let plain = strokes(&font, &text(["<c:red>", "", "", ""]));
    let each: usize = "<c:red>"
        .chars()
        .map(|ch| {
            let glyph = font.glyph(ch);
            ink(&font, (glyph.x, glyph.y), glyph.width).len()
        })
        .sum();
    assert_eq!(plain.len(), each);
}

#[test]
fn texts_out_of_view_are_forgotten() {
    let mut writer = SignInk {
        font: Some(font()),
        ..SignInk::default()
    };
    let face = WrittenFace {
        text: Arc::new(text(["Auberge", "", "", ""])),
        centre: DVec3::new(0.5, 64.5, 0.5),
        front: Face::South,
        light: PackedLight::OPEN_SKY,
    };
    let mut out = Vec::new();
    writer.write([&face, &face].into_iter(), DVec3::ZERO, &mut out);
    assert_eq!(writer.written.len(), 1, "one text, worked out once");
    assert!(
        out.iter().all(|v| v.position[2] > 0.5),
        "in front of the board"
    );
    writer.write([].into_iter(), DVec3::ZERO, &mut out);
    assert!(writer.written.is_empty());
}
