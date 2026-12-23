//! Pictures of the paintings: a few drawn layers in pack data, one image cut into as many
//! textures as the painting has cells. Coordinates are pixels from the top left corner of
//! the whole picture.

use super::color::HexColor;
use super::recipe::BASE_SIZE;
use super::{Rgba, RgbaImage, noise};
use serde::Deserialize;

const MAX_LAYERS: usize = 32;
const MAX_COUNT: u32 = 512;
/// Order in which neighbouring pixels cross to the next colour of a gradient.
const DITHER: [[i32; 2]; 2] = [[0, 2], [3, 1]];

type Point = (i32, i32);

#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
pub enum ArtLayer {
    /// Colours from the row `from` down to the row `to`, blended by a weave of pixels.
    Bands {
        from: i32,
        to: i32,
        colors: Vec<HexColor>,
    },
    Rect {
        from: Point,
        to: Point,
        color: HexColor,
    },
    /// Filled between its two radii.
    Ring {
        at: Point,
        #[serde(default)]
        inner: i32,
        outer: i32,
        color: HexColor,
    },
    Diamond {
        at: Point,
        radius: i32,
        color: HexColor,
    },
    /// `count` beams around a point, as wide as the gaps between them.
    Rays {
        at: Point,
        count: u32,
        color: HexColor,
    },
    /// Rounded hills down to the bottom, `height` pixels high around the row `base`.
    Hills {
        base: i32,
        height: i32,
        length: i32,
        seed: u64,
        crest: HexColor,
        body: HexColor,
    },
    /// Peaks, each a point and its slope down to the bottom, capped with `snow` pixels.
    Peaks {
        tops: Vec<Point>,
        snow: i32,
        light: HexColor,
        shade: HexColor,
        cap: HexColor,
    },
    /// Scattered pixels between two rows (stars, flowers, foam).
    Specks {
        from: i32,
        to: i32,
        count: u32,
        seed: u64,
        color: HexColor,
    },
    Checker {
        size: i32,
        color: HexColor,
    },
    /// A small drawing: one character per pixel, those without a colour left out.
    Drawing {
        at: Point,
        colors: std::collections::BTreeMap<char, HexColor>,
        rows: Vec<String>,
    },
    /// A frame of one pixel, `light` on the top and left.
    Frame {
        light: HexColor,
        dark: HexColor,
    },
}

pub fn validate(layers: &[ArtLayer]) -> Result<(), String> {
    if layers.is_empty() || layers.len() > MAX_LAYERS {
        return Err(format!("a painting has 1 to {MAX_LAYERS} layers"));
    }
    for layer in layers {
        let good = match layer {
            ArtLayer::Bands { from, to, colors } => from < to && !colors.is_empty(),
            ArtLayer::Rays { count, .. } => (1..=MAX_COUNT).contains(count),
            ArtLayer::Specks {
                from, to, count, ..
            } => from < to && *count <= MAX_COUNT,
            ArtLayer::Hills { length, .. } => *length > 0,
            ArtLayer::Checker { size, .. } => *size > 0,
            ArtLayer::Peaks { tops, .. } => tops.len() <= MAX_LAYERS,
            _ => true,
        };
        if !good {
            return Err(format!("impossible painting layer: {layer:?}"));
        }
    }
    Ok(())
}

/// The cell `cell` (from the top left) of a painting of `size` cells.
pub fn paint(layers: &[ArtLayer], size: (u8, u8), cell: (u8, u8)) -> RgbaImage {
    let mut image = RgbaImage::new(BASE_SIZE, BASE_SIZE, Rgba([0, 0, 0, 255]));
    let side = BASE_SIZE as i32;
    let whole = (i32::from(size.0) * side, i32::from(size.1) * side);
    for y in 0..BASE_SIZE {
        for x in 0..BASE_SIZE {
            let at = (
                x as i32 + i32::from(cell.0) * side,
                y as i32 + i32::from(cell.1) * side,
            );
            let drawn = layers.iter().rev().find_map(|layer| layer.at(at, whole));
            if let Some(color) = drawn {
                image.set(x, y, color.0);
            }
        }
    }
    image
}

impl ArtLayer {
    /// What the layer paints at a pixel, if anything.
    fn at(&self, (x, y): Point, whole: Point) -> Option<HexColor> {
        let away = |at: &Point| (i64::from(x - at.0), i64::from(y - at.1));
        match self {
            Self::Bands { from, to, colors } => {
                let steps = 4 * (colors.len() as i32 - 1);
                let (row, rows) = (y - from, to - from);
                if !(0..rows).contains(&row) {
                    return None;
                }
                let weave = DITHER[(y & 1) as usize][(x & 1) as usize];
                let index = (row * steps / rows + weave) / 4;
                colors.get(index as usize).copied()
            }
            Self::Rect { from, to, color } => {
                let inside = (from.0..=to.0).contains(&x) && (from.1..=to.1).contains(&y);
                inside.then_some(*color)
            }
            Self::Ring {
                at,
                inner,
                outer,
                color,
            } => {
                let (dx, dy) = away(at);
                let square = |r: i32| i64::from(r) * i64::from(r);
                let distance = dx * dx + dy * dy;
                (distance <= square(*outer) && (*inner == 0 || distance > square(*inner)))
                    .then_some(*color)
            }
            Self::Diamond { at, radius, color } => {
                let (dx, dy) = away(at);
                (dx.abs() + dy.abs() <= i64::from(*radius)).then_some(*color)
            }
            Self::Rays { at, count, color } => {
                let (dx, dy) = away(at);
                let turn = (dy as f32).atan2(dx as f32) / std::f32::consts::TAU + 0.5;
                let beam = (turn * 2.0 * *count as f32) as u32;
                beam.is_multiple_of(2).then_some(*color)
            }
            Self::Hills {
                base,
                height,
                length,
                seed,
                crest,
                body,
            } => {
                let top = base - (wave(*seed, x, *length) * *height as f32).round() as i32;
                match y - top {
                    ..0 => None,
                    0 => Some(*crest),
                    _ => Some(*body),
                }
            }
            Self::Peaks {
                tops,
                snow,
                light,
                shade,
                cap,
            } => {
                let nearest = (tops.iter())
                    .filter(|top| (x - top.0).abs() <= y - top.1)
                    .max_by_key(|top| (y - top.1) - (x - top.0).abs())?;
                let ragged = (noise::unit(7, x, nearest.0) * 3.0) as i32;
                let lit = x < nearest.0;
                Some(match y - nearest.1 < *snow + ragged {
                    true if lit => *cap,
                    _ if lit => *light,
                    _ => *shade,
                })
            }
            Self::Specks {
                from,
                to,
                count,
                seed,
                color,
            } => {
                let pick = |i: u32, axis: i32, span: i32| {
                    (noise::unit(*seed, i as i32, axis) * span as f32) as i32
                };
                (0..*count)
                    .any(|i| (pick(i, 0, whole.0), from + pick(i, 1, to - from)) == (x, y))
                    .then_some(*color)
            }
            Self::Checker { size, color } => ((x / size + y / size) % 2 == 0).then_some(*color),
            Self::Drawing { at, colors, rows } => {
                let row = rows.get(usize::try_from(y - at.1).ok()?)?;
                let symbol = row.chars().nth(usize::try_from(x - at.0).ok()?)?;
                colors.get(&symbol).copied()
            }
            Self::Frame { light, dark } => match (x, y) {
                (0, _) | (_, 0) => Some(*light),
                _ if x == whole.0 - 1 || y == whole.1 - 1 => Some(*dark),
                _ => None,
            },
        }
    }
}

/// A smooth line, 0 to 1.
fn wave(seed: u64, x: i32, length: i32) -> f32 {
    let (cell, part) = (x.div_euclid(length), x.rem_euclid(length));
    let t = part as f32 / length as f32;
    let smooth = t * t * (3.0 - 2.0 * t);
    let (a, b) = (noise::unit(seed, cell, 0), noise::unit(seed, cell + 1, 0));
    a + (b - a) * smooth
}

#[cfg(test)]
mod tests {
    use super::*;

    const RED: HexColor = HexColor(Rgba([255, 0, 0, 255]));
    const BLUE: HexColor = HexColor(Rgba([0, 0, 255, 255]));

    #[test]
    fn a_picture_goes_on_from_one_cell_to_the_next() {
        let layers = [
            ArtLayer::Bands {
                from: 0,
                to: 16,
                colors: vec![BLUE],
            },
            ArtLayer::Ring {
                at: (16, 8),
                inner: 0,
                outer: 3,
                color: RED,
            },
        ];
        let [left, right] = [0, 1].map(|x| paint(&layers, (2, 1), (x, 0)));
        assert_eq!(left.get(15, 8), RED.0);
        assert_eq!(right.get(0, 8), RED.0);
        assert_eq!(left.get(12, 8), BLUE.0);
        assert_eq!(right.get(4, 8), BLUE.0);
    }

    #[test]
    fn impossible_layers_are_refused() {
        assert!(validate(&[]).is_err());
        let checker = |size| ArtLayer::Checker { size, color: RED };
        assert!(validate(&[checker(0)]).is_err());
        assert!(validate(&[checker(4)]).is_ok());
        assert!(validate(&vec![checker(4); 40]).is_err());
    }
}
