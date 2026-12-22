//! Inventory-style block icons: the top, south and east faces of a cube in isometric
//! view, drawn on the CPU (also used by the wiki).

use super::{Rgba, RgbaImage};
use crate::content::Face;
use crate::shape::{FaceRect, Shape, UNIT};

/// Shade of each visible face, lit from above like the world.
const SHADES: [f32; 3] = [1.0, 0.8, 0.6];

/// `size` × `size` icon of a whole block; faces may be any (square) texture size.
pub fn block_icon(top: &RgbaImage, south: &RgbaImage, east: &RgbaImage, size: u32) -> RgbaImage {
    shape_icon(Shape::Full, [top, south, east], size)
}

/// Icon of a block of any shape, from its top, south and east textures.
pub fn shape_icon(shape: Shape, textures: [&RgbaImage; 3], size: u32) -> RgbaImage {
    let mut icon = RgbaImage::new(size, size, Rgba([0; 4]));
    let half = size as f32 / 2.0;
    for y in 0..size {
        for x in 0..size {
            // Across, from the south to the east corner, and down, both in half blocks.
            let across = (x as f32 + 0.5) / half - 1.0;
            let down = (y as f32 + 0.5) / half - 1.0;
            let closest = (shape.faces().iter())
                .filter_map(|rect| seen(rect, across, down))
                .max_by(|a, b| a.depth.total_cmp(&b.depth));
            let Some(seen) = closest else {
                continue;
            };
            let color = sample(textures[seen.texture], seen.uv.0, seen.uv.1);
            if color.0[3] > 0 {
                icon.set(x, y, shaded(color, SHADES[seen.texture]));
            }
        }
    }
    icon
}

/// Where a pixel meets a face: what to draw, and how close to the viewer it is.
struct Seen {
    texture: usize,
    uv: (f32, f32),
    depth: f32,
}

/// A point (x, y, z) of the block shows at `across = x - z` and `down = (x + z) / 2 - y`.
fn seen(rect: &FaceRect, across: f32, down: f32) -> Option<Seen> {
    let fraction = |c: u8| f32::from(c) / f32::from(UNIT);
    let plane = fraction(rect.depth);
    let (texture, [x, y, z], (a, b), uv) = match rect.face {
        Face::Up => {
            let sum = (down + plane) * 2.0;
            let (x, z) = ((sum + across) / 2.0, (sum - across) / 2.0);
            (0, [x, plane, z], (x, z), (x, z))
        }
        Face::South => {
            let x = across + plane;
            let y = (x + plane) / 2.0 - down;
            (1, [x, y, plane], (x, y), (x, 1.0 - y))
        }
        Face::East => {
            let z = plane - across;
            let y = (plane + z) / 2.0 - down;
            (2, [plane, y, z], (z, y), (1.0 - z, 1.0 - y))
        }
        _ => return None,
    };
    let [a0, b0, a1, b1] = rect.rect.map(fraction);
    ((a0..a1).contains(&a) && (b0..b1).contains(&b)).then_some(Seen {
        texture,
        uv,
        depth: x + y + z,
    })
}

fn sample(texture: &RgbaImage, u: f32, v: f32) -> Rgba {
    let x = ((u * texture.width() as f32) as u32).min(texture.width() - 1);
    let y = ((v * texture.height() as f32) as u32).min(texture.height() - 1);
    texture.get(x, y)
}

fn shaded(color: Rgba, shade: f32) -> Rgba {
    let [r, g, b, a] = color.0;
    let s = |c: u8| (f32::from(c) * shade) as u8;
    Rgba([s(r), s(g), s(b), a])
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn faces_land_where_expected() {
        let white = RgbaImage::new(16, 16, Rgba([200, 200, 200, 255]));
        let icon = block_icon(&white, &white, &white, 32);
        assert_eq!(icon.get(16, 4), Rgba([200, 200, 200, 255]), "top face");
        assert_eq!(icon.get(6, 20), Rgba([160, 160, 160, 255]), "left face");
        assert_eq!(icon.get(26, 20), Rgba([120, 120, 120, 255]), "right face");
        assert_eq!(icon.get(1, 1).0[3], 0, "corners stay transparent");
    }

    #[test]
    fn a_slab_is_half_as_high() {
        let white = RgbaImage::new(16, 16, Rgba([200, 200, 200, 255]));
        let icon = shape_icon(Shape::LOWER_HALF, [&white; 3], 32);
        assert_eq!(icon.get(16, 4).0[3], 0, "nothing in the upper half");
        assert_eq!(icon.get(16, 12), Rgba([200, 200, 200, 255]), "top face");
        assert_eq!(icon.get(6, 20), Rgba([160, 160, 160, 255]), "left face");
    }
}
