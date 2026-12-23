//! The writing on signs: each character of the interface's pixel font becomes a few ink
//! rectangles on the board. Worked out once per text and kept while the sign is near; the
//! vertices are made again only when the signs shown change, wherever the camera goes.
//! The text is only ever drawn character by character: nothing in it is interpreted.

use crate::banner_cloth::{self, HungBanner};
use crate::models::ModelVertex;
use glam::{DVec3, Vec3};
use std::collections::HashMap;
use std::sync::Arc;
use strata_core::content::{Content, Face};
use strata_core::font::Font;
use strata_core::id::Identifier;
use strata_core::light::{MAX_LIGHT, PackedLight};
use strata_core::sign_text::{SIGN_LINES, SignText};

/// The part of the board that is written on, inside its frame, in blocks.
const WIDTH: f32 = 14.0 / 16.0;
const HEIGHT: f32 = 7.0 / 16.0;
/// Font pixels the letters are raised by: a line keeps two empty ones above its capitals
/// and none under its tails.
const RAISED: f32 = 1.0;
/// In front of the board, so that both never fight for the same depth.
const LIFT: f32 = 1.0 / 128.0;

/// A sign to write.
#[derive(Debug, Clone, PartialEq)]
pub struct WrittenFace {
    pub text: Arc<SignText>,
    pub centre: DVec3,
    pub front: Face,
    pub light: PackedLight,
}

/// A rectangle of ink around the middle of the board, in blocks, `y` upwards.
#[derive(Debug, Clone, Copy, PartialEq)]
struct Stroke {
    min: [f32; 2],
    max: [f32; 2],
}

struct Written {
    strokes: Vec<Stroke>,
    used: bool,
}

#[derive(Default)]
pub struct SignInk {
    font: Option<Font>,
    layer: u32,
    written: HashMap<Arc<SignText>, Written>,
    shown: Vec<WrittenFace>,
    banners: Vec<HungBanner>,
    vertices: Vec<ModelVertex>,
}

impl SignInk {
    /// `font` is the pixel font whatever the interface uses: a TrueType one would be a
    /// cloud of rectangles.
    pub fn new(content: &Content, font: Option<Font>) -> Self {
        let ink = Identifier::new("strata", "sign_ink").ok();
        let layer = ink.and_then(|ink| content.textures.layer(&ink));
        Self {
            font,
            layer: layer.map_or(0, |layer| u32::from(layer.0)),
            ..Self::default()
        }
    }

    /// Writes `faces` and paints `banners`, unless they are those already there; returns
    /// whether anything changed. Texts gone from view are forgotten.
    pub fn refresh(&mut self, faces: &[WrittenFace], banners: &[HungBanner]) -> bool {
        if self.shown == faces && self.banners == banners {
            return false;
        }
        self.shown.clear();
        self.shown.extend_from_slice(faces);
        self.banners.clear();
        self.banners.extend_from_slice(banners);
        self.vertices.clear();
        let anchor = self.anchor();
        for banner in &self.banners {
            banner_cloth::place(banner, anchor, &mut self.vertices);
        }
        let Some(font) = &self.font else {
            return true;
        };
        for written in self.written.values_mut() {
            written.used = false;
        }
        for face in &self.shown {
            let written = (self.written.entry(Arc::clone(&face.text))).or_insert_with(|| Written {
                strokes: strokes(font, &face.text),
                used: true,
            });
            written.used = true;
            place(
                &written.strokes,
                face,
                self.layer,
                anchor,
                &mut self.vertices,
            );
        }
        self.written.retain(|_, written| written.used);
        true
    }

    /// The ink, around `anchor`: vertices keep small numbers whatever the coordinates.
    pub fn vertices(&self) -> &[ModelVertex] {
        &self.vertices
    }

    pub fn anchor(&self) -> DVec3 {
        let banner = || self.banners.first().map(|banner| banner.centre);
        let sign = self.shown.first().map(|face| face.centre);
        sign.or_else(banner).unwrap_or(DVec3::ZERO)
    }
}

fn place(
    strokes: &[Stroke],
    face: &WrittenFace,
    layer: u32,
    anchor: DVec3,
    out: &mut Vec<ModelVertex>,
) {
    let (x, _, z) = face.front.offset();
    let front = Vec3::new(x as f32, 0.0, z as f32);
    let right = Vec3::new(front.z, 0.0, -front.x);
    let origin = (face.centre - anchor).as_vec3() + front * LIFT;
    let max = f32::from(MAX_LIGHT);
    let light = [face.light.sky(), face.light.block()].map(|level| f32::from(level) / max);
    for stroke in strokes {
        let corner = |x: f32, y: f32| ModelVertex {
            position: (origin + right * x + Vec3::Y * y).to_array(),
            uv: [0.5; 2],
            layer,
            shade: 1.0,
            light,
            tint: ModelVertex::NEUTRAL,
        };
        let [a, b, c, d] = [
            corner(stroke.min[0], stroke.min[1]),
            corner(stroke.max[0], stroke.min[1]),
            corner(stroke.max[0], stroke.max[1]),
            corner(stroke.min[0], stroke.max[1]),
        ];
        out.extend([a, b, c, a, c, d]);
    }
}

/// Lines centred on the board, all at the size at which the longest one fits.
fn strokes(font: &Font, text: &SignText) -> Vec<Stroke> {
    let widest = text.0.iter().map(|line| font.width(line)).max();
    let rows = SIGN_LINES as u32 * font.line_height;
    let pixel = (WIDTH / widest.unwrap_or(0).max(1) as f32).min(HEIGHT / rows.max(1) as f32);
    let mut strokes = Vec::new();
    for (row, line) in text.0.iter().enumerate() {
        let mut pen = -(font.width(line) as f32) * pixel / 2.0;
        let middle = HEIGHT / 2.0 - (row as f32 + 0.5) * HEIGHT / SIGN_LINES as f32;
        let top = middle + (font.line_height as f32 / 2.0 + RAISED) * pixel;
        for ch in line.chars() {
            let glyph = font.glyph(ch);
            for [x, y, w, h] in ink(font, (glyph.x, glyph.y), glyph.width) {
                strokes.push(Stroke {
                    min: [pen + x as f32 * pixel, top - (y + h) as f32 * pixel],
                    max: [pen + (x + w) as f32 * pixel, top - y as f32 * pixel],
                });
            }
            pen += glyph.advance as f32 * pixel;
        }
    }
    strokes
}

/// The inked pixels of a glyph as few rectangles `[x, y, w, h]`: runs along each row,
/// each grown down over the rows holding the same run.
fn ink(font: &Font, (left, top): (u32, u32), width: u32) -> Vec<[u32; 4]> {
    let mut found: Vec<[u32; 4]> = Vec::new();
    for y in 0..font.line_height {
        let mut x = 0;
        while x < width {
            let inked = |x: u32| x < width && font.atlas.get(left + x, top + y).0[3] > 127;
            let start = x;
            while inked(x) {
                x += 1;
            }
            if x == start {
                x += 1;
                continue;
            }
            let run = [start, x - start];
            match (found.iter_mut()).find(|[a, b, w, h]| [*a, *w] == run && b + *h == y) {
                Some(above) => above[3] += 1,
                None => found.push([start, y, x - start, 1]),
            }
        }
    }
    found
}

#[cfg(test)]
#[path = "sign_ink_tests.rs"]
#[allow(clippy::unwrap_used)]
mod tests;
