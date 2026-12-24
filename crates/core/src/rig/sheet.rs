//! The unfolded skin of a rig: what a picture must cover, and pictures that show it to
//! whoever draws one.

use super::{Cube, Rig};
use crate::font::Font;
use crate::texture::{Rect, Rgba, RgbaImage, unfold};

/// Below, a pixel is not drawn.
const VISIBLE: u8 = 128;
/// Pixels of the guide for each pixel of the skin: room for the words.
const GUIDE_SCALE: u32 = 16;
const INK: Rgba = Rgba::rgb(24, 20, 18);
const PAPER: Rgba = Rgba::rgb(240, 236, 226);
/// Of the faces in `unfold` order: up, down, north, south, east, west.
const FACE_LIGHT: [f32; 6] = [0.92, 0.64, 1.0, 0.72, 0.84, 0.77];
pub const FACE_KEYS: [&str; 6] = [
    "skin-face-top",
    "skin-face-bottom",
    "skin-face-front",
    "skin-face-back",
    "skin-face-right",
    "skin-face-left",
];
pub const LAYER_KEYS: [&str; 2] = ["skin-layer-base", "skin-layer-over"];

impl Cube {
    /// The second, larger layer, which may have holes.
    fn is_over(&self) -> bool {
        self.inflate > 0.0
    }

    fn faces(&self) -> [Rect; 6] {
        unfold(self.uv, self.size)
    }
}

impl Rig {
    /// The first clear pixel of `skin` where the model would show a hole, from its top left
    /// corner; `skin` must fit the rig.
    pub fn hole_in(&self, skin: &RgbaImage) -> Option<(u32, u32)> {
        let factor = self.skin_factor(skin)?;
        let faces = (self.cubes.iter().filter(|cube| !cube.is_over())).flat_map(Cube::faces);
        let holes = faces
            .flat_map(|face| pixels(face, factor).filter(|&(x, y)| skin.get(x, y).0[3] < VISIBLE));
        holes.min_by_key(|&(x, y)| (y, x))
    }

    /// A skin to paint over: one hue for each part, the front the lightest; the second layer
    /// is only outlined.
    pub fn skin_template(&self) -> RgbaImage {
        let (width, height) = self.texture_size;
        let mut image = RgbaImage::new(width, height, Rgba([0; 4]));
        for cube in &self.cubes {
            for (face, light) in cube.faces().into_iter().zip(FACE_LIGHT) {
                let color = tint(cube.bone, self.bones.len(), light);
                for (x, y) in pixels(face, 1) {
                    let edge = x == face.x
                        || y == face.y
                        || x + 1 == face.x + face.width
                        || y + 1 == face.y + face.height;
                    if edge || !cube.is_over() {
                        image.set(x, y, color);
                    }
                }
            }
        }
        image
    }

    /// The template, large, with the name of every part, layer and face. `name` translates
    /// `skin-zone-<bone>`, `LAYER_KEYS` and `FACE_KEYS`.
    pub fn skin_guide(&self, font: &Font, name: &dyn Fn(&str) -> String) -> RgbaImage {
        let template = self.skin_template();
        let (width, height) = self.texture_size;
        let mut guide = RgbaImage::new(width * GUIDE_SCALE, height * GUIDE_SCALE, PAPER);
        for y in 0..guide.height() {
            for x in 0..guide.width() {
                let color = template.get(x / GUIDE_SCALE, y / GUIDE_SCALE);
                let line = x % GUIDE_SCALE == 0 || y % GUIDE_SCALE == 0;
                if color.0[3] > 0 {
                    let shade = if line { 0.88 } else { 1.0 };
                    guide.set(x, y, scaled(color, shade));
                }
            }
        }
        for cube in &self.cubes {
            let (w, _, d) = cube.size;
            let corner = |x| Rect {
                x: cube.uv.0 + x,
                y: cube.uv.1,
                width: d,
                height: d,
            };
            let bone = &self.bones[cube.bone].name;
            let layer = LAYER_KEYS[usize::from(cube.is_over())];
            write(
                &mut guide,
                font,
                &name(&format!("skin-zone-{bone}")),
                corner(0),
            );
            write(&mut guide, font, &name(layer), corner(d + 2 * w));
            for (face, key) in cube.faces().into_iter().zip(FACE_KEYS) {
                write(&mut guide, font, &name(key), face);
            }
        }
        guide
    }
}

fn pixels(face: Rect, factor: u32) -> impl Iterator<Item = (u32, u32)> {
    let columns = face.x * factor..(face.x + face.width) * factor;
    let rows = face.y * factor..(face.y + face.height) * factor;
    rows.flat_map(move |y| columns.clone().map(move |x| (x, y)))
}

/// Hues as far apart as there are bones.
fn tint(bone: usize, bones: usize, light: f32) -> Rgba {
    let hue = bone as f32 / bones.max(1) as f32 * std::f32::consts::TAU;
    let part = |turn: f32| (185.0 + 60.0 * (hue + turn).cos()) * light;
    let third = std::f32::consts::TAU / 3.0;
    Rgba::rgb(part(0.0) as u8, part(-third) as u8, part(third) as u8)
}

fn scaled(Rgba([r, g, b, a]): Rgba, by: f32) -> Rgba {
    let [r, g, b] = [r, g, b].map(|c| (f32::from(c) * by) as u8);
    Rgba([r, g, b, a])
}

/// `text` in the middle of `area` (pixels of the skin), a word a line.
fn write(guide: &mut RgbaImage, font: &Font, text: &str, area: Rect) {
    let words: Vec<&str> = text.split(' ').collect();
    let height = font.line_height * words.len() as u32;
    let middle = |at: u32, side: u32| (2 * at + side) * GUIDE_SCALE / 2;
    let mut top = middle(area.y, area.height).saturating_sub(height / 2);
    for word in words {
        let mut pen = middle(area.x, area.width).saturating_sub(font.width(word) / 2);
        for ch in word.chars() {
            let glyph = font.glyph(ch);
            for y in 0..font.line_height {
                for x in 0..glyph.width {
                    let (to_x, to_y) = (pen + x, top + y);
                    let inside = to_x < guide.width() && to_y < guide.height();
                    if inside && font.atlas.get(glyph.x + x, glyph.y + y).0[3] >= VISIBLE {
                        guide.set(to_x, to_y, INK);
                    }
                }
            }
            pen += glyph.advance;
        }
        top += font.line_height;
    }
}

#[cfg(test)]
#[path = "sheet_tests.rs"]
mod tests;
