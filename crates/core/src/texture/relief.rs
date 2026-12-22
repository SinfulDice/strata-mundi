//! Carving a texture: joints, bevels and cracks as light and shadow over any material.

use super::recipe::BASE_SIZE;
use super::{Rgba, RgbaImage};

/// Brightness by character, from `1`.
const LEVELS: [f32; 8] = [0.88, 0.76, 0.62, 0.48, 1.08, 1.16, 1.26, 1.4];

fn level(symbol: u8) -> Option<f32> {
    match symbol {
        b'.' => Some(1.0),
        _ => LEVELS.get(usize::from(symbol.checked_sub(b'1')?)).copied(),
    }
}

pub fn validate(smooth: f32, rows: &[String]) -> Result<(), String> {
    if !(0.0..=1.0).contains(&smooth) {
        return Err("`smooth` must be between 0 and 1".into());
    }
    let size = BASE_SIZE as usize;
    let square = rows.len() == size && rows.iter().all(|row| row.len() == size);
    if !square
        || rows
            .iter()
            .flat_map(|row| row.bytes())
            .any(|c| level(c).is_none())
    {
        return Err(format!(
            "relief: {size} rows of {size} characters among `.` and `1` to `8`"
        ));
    }
    Ok(())
}

/// Works at any resolution of `base`.
pub fn carve(mut base: RgbaImage, smooth: f32, rows: &[String]) -> RgbaImage {
    let mean = mean(&base);
    let scale = (base.width() / BASE_SIZE).max(1);
    for y in 0..base.height() {
        for x in 0..base.width() {
            let row = rows
                .get((y / scale) as usize)
                .map_or(&[][..], |row| row.as_bytes());
            let shade = row
                .get((x / scale) as usize)
                .and_then(|&c| level(c))
                .unwrap_or(1.0);
            let Rgba([r, g, b, a]) = base.get(x, y);
            let color = [r, g, b].map(f32::from);
            let [r, g, b] = std::array::from_fn(|i| {
                let even = color[i] + (mean[i] - color[i]) * smooth;
                (even * shade).round().clamp(0.0, 255.0) as u8
            });
            base.set(x, y, Rgba([r, g, b, a]));
        }
    }
    base
}

fn mean(image: &RgbaImage) -> [f32; 3] {
    let mut sum = [0.0; 3];
    for y in 0..image.height() {
        for x in 0..image.width() {
            let color = image.get(x, y).0;
            (0..3).for_each(|i| sum[i] += f32::from(color[i]));
        }
    }
    let count = (image.width() * image.height()).max(1) as f32;
    sum.map(|total| total / count)
}
