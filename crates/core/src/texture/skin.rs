//! Textures of articulated models: any size, painted by layers over the unfolded cubes.
//! Colours come from the palette like every other texture.

use super::color::Palette;
use super::recipe::{BASE_SIZE, ColorRef, Painter, Pattern, TextureRecipe};
use super::{Rgba, RgbaImage, noise, patterns};
use crate::id::Identifier;
use serde::Deserialize;
use std::collections::BTreeMap;

pub const MAX_SKIN_SIDE: u32 = 512;
const MIN_SKIN_SIDE: u32 = 16;
const MAX_LAYERS: usize = 256;

/// `skins/<name>.ron`.
#[derive(Debug, Clone, Deserialize)]
pub enum SkinRecipe {
    /// Layers painted in order on a clear picture.
    Skin {
        size: (u32, u32),
        #[serde(default)]
        colors: BTreeMap<char, ColorRef>,
        layers: Vec<SkinLayer>,
    },
    /// Another drawn skin with some palette ramps swapped.
    Recolor {
        base: Identifier,
        swap: BTreeMap<String, String>,
    },
}

#[derive(Debug, Clone, Deserialize)]
pub enum SkinLayer {
    /// A pattern over a rectangle, repeated every 16 pixels.
    Fill {
        at: (u32, u32),
        size: (u32, u32),
        ramp: String,
        pattern: Pattern,
    },
    /// A pattern over the six faces of an unfolded cube, their borders darkened by
    /// `edge` (0 to 1).
    Cube {
        uv: (u32, u32),
        size: (u32, u32, u32),
        ramp: String,
        pattern: Pattern,
        #[serde(default)]
        edge: f32,
    },
    /// Text pixels, `.` leaving what is under.
    Drawing { at: (u32, u32), rows: Vec<String> },
}

/// Pixels of a texture, from its top left corner.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Rect {
    pub x: u32,
    pub y: u32,
    pub width: u32,
    pub height: u32,
}

/// Faces of a cube of `size` pixels unfolded at `(u, v)`, in `Face` order (up, down,
/// north, south, east, west): top and bottom on the first strip, then east (the right side
/// of a creature looking north), north (its front), west and south.
pub fn unfold((u, v): (u32, u32), (w, h, d): (u32, u32, u32)) -> [Rect; 6] {
    let rect = |x, y, width, height| Rect {
        x: u + x,
        y: v + y,
        width,
        height,
    };
    [
        rect(d, 0, w, d),
        rect(d + w, 0, w, d),
        rect(d, d, w, h),
        rect(2 * d + w, d, w, h),
        rect(0, d, d, h),
        rect(d + w, d, d, h),
    ]
}

/// Width and height of an unfolded cube.
pub fn unfolded_size((w, h, d): (u32, u32, u32)) -> (u32, u32) {
    (2 * (w + d), d + h)
}

/// Paints `layers`; `swap` renames ramps, `seed` places the grain.
pub fn paint_skin(
    size: (u32, u32),
    colors: &BTreeMap<char, ColorRef>,
    layers: &[SkinLayer],
    (palette, swap, seed): (&Palette, &BTreeMap<String, String>, u64),
) -> Result<RgbaImage, String> {
    check_size(size)?;
    if layers.len() > MAX_LAYERS {
        return Err(format!("a skin has at most {MAX_LAYERS} layers"));
    }
    let mut image = RgbaImage::new(size.0, size.1, Rgba([0; 4]));
    paint_layers(&mut image, colors, layers, (palette, swap, seed))?;
    Ok(image)
}

/// Paints `layers` over `image`, as `paint_skin` does.
pub fn paint_layers(
    image: &mut RgbaImage,
    colors: &BTreeMap<char, ColorRef>,
    layers: &[SkinLayer],
    (palette, swap, seed): (&Palette, &BTreeMap<String, String>, u64),
) -> Result<(), String> {
    for (index, layer) in layers.iter().enumerate() {
        let painter = Painter {
            palette,
            swap,
            seed: seed ^ u64::from(noise::hash(seed, index as i32, 0)),
        };
        layer
            .paint(image, colors, &painter)
            .map_err(|message| format!("layer {}: {message}", index + 1))?;
    }
    Ok(())
}

pub fn check_size((width, height): (u32, u32)) -> Result<(), String> {
    let good = |side: u32| (MIN_SKIN_SIDE..=MAX_SKIN_SIDE).contains(&side);
    if good(width) && good(height) {
        return Ok(());
    }
    Err(format!(
        "skin is {width}×{height} px; sides go from {MIN_SKIN_SIDE} to {MAX_SKIN_SIDE}"
    ))
}

impl SkinLayer {
    /// The ramp it takes its colours from; drawings name theirs in the recipe's `colors`.
    pub fn ramp(&self) -> Option<&str> {
        match self {
            Self::Fill { ramp, .. } | Self::Cube { ramp, .. } => Some(ramp),
            Self::Drawing { .. } => None,
        }
    }

    fn paint(
        &self,
        image: &mut RgbaImage,
        colors: &BTreeMap<char, ColorRef>,
        painter: &Painter<'_>,
    ) -> Result<(), String> {
        match self {
            Self::Fill {
                at,
                size,
                ramp,
                pattern,
            } => {
                let area = Rect {
                    x: at.0,
                    y: at.1,
                    width: size.0,
                    height: size.1,
                };
                fill(image, area, &tile(ramp, pattern, painter)?)
            }
            Self::Cube {
                uv,
                size,
                ramp,
                pattern,
                edge,
            } => {
                if !(0.0..=1.0).contains(edge) {
                    return Err("`edge` must be between 0 and 1".into());
                }
                let tile = tile(ramp, pattern, painter)?;
                for face in checked_unfold(*uv, *size)? {
                    fill(image, face, &tile)?;
                    darken_border(image, face, *edge);
                }
                Ok(())
            }
            Self::Drawing { at, rows } => draw_rows(image, *at, rows, colors, painter),
        }
    }
}

/// Refuses sizes whose sums would overflow.
fn checked_unfold(uv: (u32, u32), size: (u32, u32, u32)) -> Result<[Rect; 6], String> {
    let largest = [uv.0, uv.1, size.0, size.1, size.2].into_iter().max();
    if largest > Some(MAX_SKIN_SIDE) {
        return Err("cube outside the skin".into());
    }
    Ok(unfold(uv, size))
}

fn tile(ramp: &str, pattern: &Pattern, painter: &Painter<'_>) -> Result<RgbaImage, String> {
    let recipe = TextureRecipe::Material {
        ramp: ramp.to_owned(),
        pattern: pattern.clone(),
    };
    recipe.validate()?;
    let blank = RgbaImage::new(BASE_SIZE, BASE_SIZE, Rgba([0; 4]));
    patterns::paint(blank, painter.ramp(ramp)?, pattern, painter)
}

fn fill(image: &mut RgbaImage, area: Rect, tile: &RgbaImage) -> Result<(), String> {
    let right = area.x.saturating_add(area.width);
    let bottom = area.y.saturating_add(area.height);
    if right > image.width() || bottom > image.height() {
        return Err(format!(
            "goes to ({right}, {bottom}), outside a skin of {}×{} px",
            image.width(),
            image.height()
        ));
    }
    for y in area.y..bottom {
        for x in area.x..right {
            let pixel = tile.get(x % BASE_SIZE, y % BASE_SIZE);
            if pixel.0[3] > 0 {
                image.set(x, y, pixel);
            }
        }
    }
    Ok(())
}

/// Light comes from the top left: the other two borders are twice as dark.
fn darken_border(image: &mut RgbaImage, area: Rect, edge: f32) {
    for y in 0..area.height {
        for x in 0..area.width {
            let dark = if x + 1 == area.width || y + 1 == area.height {
                edge
            } else if x == 0 || y == 0 {
                edge / 2.0
            } else {
                continue;
            };
            let (x, y) = (area.x + x, area.y + y);
            let Rgba([r, g, b, a]) = image.get(x, y);
            let [r, g, b] = [r, g, b].map(|c| (f32::from(c) * (1.0 - dark)).round() as u8);
            image.set(x, y, Rgba([r, g, b, a]));
        }
    }
}

fn draw_rows(
    image: &mut RgbaImage,
    at: (u32, u32),
    rows: &[String],
    colors: &BTreeMap<char, ColorRef>,
    painter: &Painter<'_>,
) -> Result<(), String> {
    if at.0 >= image.width() || at.1 >= image.height() {
        return Err(format!("drawing starts at {at:?}, outside the skin"));
    }
    for (y, row) in (at.1..).zip(rows) {
        for (x, symbol) in (at.0..).zip(row.chars()) {
            if symbol == '.' {
                continue;
            }
            if x >= image.width() || y >= image.height() {
                return Err(format!("drawing goes to ({x}, {y}), outside the skin"));
            }
            let color = colors
                .get(&symbol)
                .ok_or_else(|| format!("drawing uses `{symbol}` which has no color"))?;
            image.set(x, y, painter.color(color)?);
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn paint(text: &str, swap: &[(&str, &str)]) -> Result<RgbaImage, String> {
        let mut palette = Palette::default();
        palette.merge(
            ron::from_str(r##"{"hide": ["#808080"], "moss": ["#00ff00"]}"##).map_err(|_| "ron")?,
        );
        let swap = (swap.iter())
            .map(|(a, b)| ((*a).to_owned(), (*b).to_owned()))
            .collect();
        match ron::from_str(text).map_err(|e| format!("{e}"))? {
            SkinRecipe::Skin {
                size,
                colors,
                layers,
            } => paint_skin(size, &colors, &layers, (&palette, &swap, 7)),
            SkinRecipe::Recolor { .. } => Err("recolor".into()),
        }
    }

    const PLAIN: &str = "pattern: Noise(cells: (1, 1), octaves: 1)";

    #[test]
    fn layers_paint_over_each_other_and_ramps_swap() {
        let text = format!(
            r##"Skin(size: (32, 16), colors: {{'a': "#ff0000", 'h': ("hide", 0)}}, layers: [
                Cube(uv: (0, 0), size: (4, 4, 4), ramp: "hide", {PLAIN}, edge: 0.5),
                Drawing(at: (20, 2), rows: ["a.h"]),
            ])"##
        );
        let image = paint(&text, &[]).unwrap();
        assert_eq!((image.width(), image.height()), (32, 16));
        assert_eq!(image.get(0, 0), Rgba([0; 4]), "outside the faces");
        assert_eq!(image.get(5, 1), Rgba::rgb(128, 128, 128));
        assert_eq!(image.get(7, 7), Rgba::rgb(64, 64, 64), "darker border");
        assert_eq!(image.get(20, 2), Rgba::rgb(255, 0, 0));
        assert_eq!(image.get(21, 2), Rgba([0; 4]));
        let green = paint(&text, &[("hide", "moss")]).unwrap();
        assert_eq!(green.get(22, 2), Rgba::rgb(0, 255, 0));
    }

    #[test]
    fn faces_of_an_unfolded_cube_touch_without_overlapping() {
        let (size, mut seen) = ((3, 4, 5), std::collections::HashSet::new());
        for face in unfold((2, 1), size) {
            for y in face.y..face.y + face.height {
                for x in face.x..face.x + face.width {
                    assert!(seen.insert((x, y)), "({x}, {y}) twice");
                }
            }
        }
        assert_eq!(seen.len(), 2 * (3 * 4 + 4 * 5 + 5 * 3));
        let (width, height) = unfolded_size(size);
        assert!(seen.iter().all(|&(x, y)| x < 2 + width && y < 1 + height));
    }

    #[test]
    fn wrong_layers_are_refused() {
        let error = |size: &str, layer: &str| {
            paint(&format!("Skin(size: {size}, layers: [{layer}])"), &[]).unwrap_err()
        };
        let cube = |uv: &str| format!(r#"Cube(uv: {uv}, size: (8, 8, 8), ramp: "hide", {PLAIN})"#);
        assert!(error("(32, 32)", &cube("(8, 0)")).contains("outside a skin"));
        assert!(error("(32, 32)", &cube("(4294967295, 0)")).contains("outside the skin"));
        assert!(error("(8, 9000)", "").contains("8×9000"));
        let drawing = r#"Drawing(at: (0, 0), rows: ["x"])"#;
        assert!(error("(32, 32)", drawing).contains("`x` which has no color"));
        for at in ["(4294967295, 0)", "(0, 4294967295)"] {
            let drawing = format!(r#"Drawing(at: {at}, rows: ["..", ".."])"#);
            assert!(error("(32, 32)", &drawing).contains("outside the skin"));
        }
        let unknown = cube("(0, 0)").replace("hide", "nope");
        assert!(error("(32, 32)", &unknown).contains("ramp `nope`"));
    }
}
