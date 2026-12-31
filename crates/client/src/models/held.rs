//! Things in a hand: blocks as they are, pictures given a pixel of thickness. In the
//! item's cube, the way grips place it (`Grip`).

use super::{Corner, ModelMesh, SHADES, mesh_between};
use glam::{Vec2, Vec3};
use strata_core::content::{Content, Item, ItemKind, TextureId};
use strata_core::shape::{Shape, UNIT};
use strata_core::texture::RgbaImage;

/// Pixels a side a picture's edges are cut in, at most.
const MAX_GRID: u32 = 32;
/// Front (south) and back of a picture in the cube.
const FRONT: f32 = 8.5 / 16.0;
const BACK: f32 = 7.5 / 16.0;

pub(super) fn held_mesh(content: &Content, item: &Item, stage: Option<u8>) -> ModelMesh {
    let drawn = stage.and_then(|stage| {
        let bow = item.bow.as_ref()?;
        bow.frames.get(usize::from(stage)).copied()
    });
    let block = match item.kind {
        ItemKind::Block(id) => content.blocks.get(id),
        ItemKind::Flat(_) => None,
    };
    let icon = match item.kind {
        ItemKind::Block(_) => block.and_then(|block| block.flat_icon()),
        ItemKind::Flat(texture) => Some(texture),
    };
    let mesh = match drawn.or(icon) {
        Some(texture) => picture(content, texture),
        None => {
            let layers = block.map_or([0; 6], |b| b.faces.map(|face| u32::from(face.0)));
            let shape = block.map_or(Shape::Full, |b| b.item_shape());
            let corner = |c: [u8; 3]| Vec3::from(c.map(|c| f32::from(c) / f32::from(UNIT)));
            let boxes = shape.boxes().iter().map(|b| (corner(b.min), corner(b.max)));
            mesh_between(&boxes.collect::<Vec<_>>(), layers, 1.0)
        }
    };
    ModelMesh {
        paint: item.paint,
        ..mesh
    }
}

fn picture(content: &Content, texture: TextureId) -> ModelMesh {
    let layer = u32::from(texture.0);
    let mut corners = Vec::new();
    let mut quad = |points: [(Vec3, Vec2); 4], shade: f32| {
        corners.extend([0, 1, 2, 0, 2, 3].map(|i: usize| Corner {
            position: points[i].0,
            uv: points[i].1,
            shade,
            layer,
        }));
    };
    let sheet = [(0.0, 0.0), (1.0, 0.0), (1.0, 1.0), (0.0, 1.0)];
    for (z, shade) in [(FRONT, SHADES[3]), (BACK, SHADES[2])] {
        quad(
            sheet.map(|(x, y)| (Vec3::new(x, y, z), Vec2::new(x, 1.0 - y))),
            shade,
        );
    }
    if let Some(image) = content.textures.images.get(texture) {
        for edge in edges(image) {
            quad(edge.corners(), edge.shade);
        }
    }
    ModelMesh {
        corners,
        radius: 3.0_f32.sqrt(),
        paint: None,
    }
}

/// The side of a painted pixel beside a clear one, from `a` to `b` in the picture.
#[derive(Debug, Clone, Copy)]
struct Edge {
    a: Vec2,
    b: Vec2,
    uv: Vec2,
    shade: f32,
}

impl Edge {
    fn corners(self) -> [(Vec3, Vec2); 4] {
        let Self { a, b, uv, .. } = self;
        [(a, BACK), (b, BACK), (b, FRONT), (a, FRONT)]
            .map(|(p, z)| (Vec3::new(p.x, 1.0 - p.y, z), uv))
    }
}

fn edges(image: &RgbaImage) -> Vec<Edge> {
    let grid = image.width().min(image.height()).clamp(1, MAX_GRID) as i32;
    let centre = |x: i32, y: i32| Vec2::new(x as f32 + 0.5, y as f32 + 0.5) / grid as f32;
    let painted = |x: i32, y: i32| {
        let inside = (0..grid).contains(&x) && (0..grid).contains(&y);
        let at = centre(x, y) * Vec2::new(image.width() as f32, image.height() as f32);
        inside && image.get(at.x as u32, at.y as u32).0[3] >= 128
    };
    // Neighbour, then both ends of the side (in pixels), by side: top, bottom, right, left.
    let sides = [
        ((0, -1), (0, 0), (1, 0), SHADES[0]),
        ((0, 1), (0, 1), (1, 1), SHADES[1]),
        ((1, 0), (1, 0), (1, 1), SHADES[4]),
        ((-1, 0), (0, 0), (0, 1), SHADES[5]),
    ];
    let mut edges = Vec::new();
    for (x, y) in (0..grid).flat_map(|y| (0..grid).map(move |x| (x, y))) {
        if !painted(x, y) {
            continue;
        }
        for ((dx, dy), a, b, shade) in sides {
            if painted(x + dx, y + dy) {
                continue;
            }
            let corner = |(i, j)| Vec2::new((x + i) as f32, (y + j) as f32) / grid as f32;
            edges.push(Edge {
                a: corner(a),
                b: corner(b),
                uv: centre(x, y),
                shade,
            });
        }
    }
    edges
}

#[cfg(test)]
mod tests {
    use super::*;
    use strata_core::texture::Rgba;

    #[test]
    fn only_the_outline_of_a_picture_has_edges() {
        let mut image = RgbaImage::new(16, 16, Rgba([0; 4]));
        for (x, y) in [(4, 4), (5, 4), (4, 5), (5, 5)] {
            image.set(x, y, Rgba::rgb(200, 10, 10));
        }
        let edges = edges(&image);
        assert_eq!(edges.len(), 8);
        for edge in edges {
            let at = edge.uv * 16.0;
            assert_eq!(image.get(at.x as u32, at.y as u32).0[3], 255);
            assert!(edge.a.distance(edge.b) > 0.0);
        }
    }

    #[test]
    fn a_large_picture_keeps_a_bounded_number_of_edges() {
        let mut image = RgbaImage::new(256, 256, Rgba([0; 4]));
        for (x, y) in (0..256).flat_map(|y| (0..256).map(move |x| (x, y))) {
            if (x / 8 + y / 8) % 2 == 0 {
                image.set(x, y, Rgba::rgb(1, 2, 3));
            }
        }
        assert_eq!(edges(&image).len(), (32 * 32 / 2) * 4);
    }
}
