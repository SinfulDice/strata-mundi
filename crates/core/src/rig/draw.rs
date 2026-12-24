//! A posed model drawn without a card, on a clear background: portraits of the interface
//! and of the wiki.

use super::{Rig, RigQuad};
use crate::texture::{Rgba, RgbaImage, shaded};
use glam::{Affine3A, Vec2, Vec3};

/// Draws `models`, which share `pose` (a rig and those worn over it), each with its skin.
/// `view` goes from the model to the picture: pixels to the right, pixels down, and
/// blocks towards the viewer.
pub fn draw(
    models: &[(&Rig, &RgbaImage)],
    pose: &[Affine3A],
    view: Affine3A,
    size: (u32, u32),
) -> RgbaImage {
    let mut canvas = Canvas {
        image: RgbaImage::new(size.0, size.1, Rgba([0; 4])),
        depths: vec![f32::NEG_INFINITY; size.0 as usize * size.1 as usize],
    };
    for (rig, skin) in models {
        for quad in rig.quads() {
            if let Some(bone) = pose.get(quad.bone) {
                canvas.face(&quad, *bone, view, skin);
            }
        }
    }
    canvas.image
}

struct Canvas {
    image: RgbaImage,
    depths: Vec<f32>,
}

impl Canvas {
    fn face(&mut self, quad: &RigQuad, bone: Affine3A, view: Affine3A, skin: &RgbaImage) {
        let [corner, below, _, beside] = quad.corners;
        let place = |(point, _): (Vec3, Vec2)| (view * bone).transform_point3(point);
        let origin = place(corner);
        let (right, down) = (place(beside) - origin, place(below) - origin);
        // Right then down turn clockwise on the picture when the face is seen from outside.
        let area = right.x * down.y - right.y * down.x;
        if area <= f32::EPSILON {
            return;
        }
        let shade = face_shade(bone.transform_vector3(quad.normal));
        let far = origin + right + down;
        let corners = [origin, origin + right, origin + down, far].map(|p| p.truncate());
        let low = corners.into_iter().fold(Vec2::MAX, Vec2::min);
        let high = corners.into_iter().fold(Vec2::MIN, Vec2::max);
        let end = |high: f32, side: u32| (high.ceil().max(0.0) as u32).min(side);
        for y in low.y.max(0.0) as u32..end(high.y, self.image.height()) {
            for x in low.x.max(0.0) as u32..end(high.x, self.image.width()) {
                let at = Vec2::new(x as f32 + 0.5, y as f32 + 0.5) - origin.truncate();
                let across = (at.x * down.y - at.y * down.x) / area;
                let along = (right.x * at.y - right.y * at.x) / area;
                if !(0.0..1.0).contains(&across) || !(0.0..1.0).contains(&along) {
                    continue;
                }
                let uv = corner.1 + (beside.1 - corner.1) * across + (below.1 - corner.1) * along;
                let color = sample(skin, uv);
                let depth = origin.z + right.z * across + down.z * along;
                let index = (y * self.image.width() + x) as usize;
                if color.0[3] >= 128 && depth > self.depths[index] {
                    self.depths[index] = depth;
                    self.image.set(x, y, shaded(color, shade));
                }
            }
        }
    }
}

fn sample(skin: &RgbaImage, uv: Vec2) -> Rgba {
    let pixel = |part: f32, side: u32| ((part * side as f32) as u32).min(side - 1);
    skin.get(pixel(uv.x, skin.width()), pixel(uv.y, skin.height()))
}

/// As in the game (`creature.wgsl`).
fn face_shade(normal: Vec3) -> f32 {
    let part = normal * normal;
    let vertical = if normal.y > 0.0 { 1.0 } else { 0.5 };
    part.x * 0.6 + part.y * vertical + part.z * 0.8
}
