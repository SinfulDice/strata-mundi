//! The faces of a rig, for the renderer to turn into a mesh once.

use super::{Cube, Rig};
use crate::texture::{Rect, unfold};
use glam::{Vec2, Vec3};

/// One face in the model at rest; the matrix of its bone puts it in place.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct RigQuad {
    pub bone: usize,
    pub normal: Vec3,
    /// Position (blocks) and texture place (0 to 1 over the skin): top left, bottom left,
    /// bottom right, top right of the picture, counter-clockwise seen from outside.
    pub corners: [(Vec3, Vec2); 4],
}

/// Outward direction of each face, in `Face` order, and the directions of the right and
/// of the bottom of its picture.
const FACES: [[Vec3; 3]; 6] = [
    [Vec3::Y, Vec3::NEG_X, Vec3::NEG_Z],
    [Vec3::NEG_Y, Vec3::NEG_X, Vec3::Z],
    [Vec3::NEG_Z, Vec3::NEG_X, Vec3::NEG_Y],
    [Vec3::Z, Vec3::X, Vec3::NEG_Y],
    [Vec3::X, Vec3::NEG_Z, Vec3::NEG_Y],
    [Vec3::NEG_X, Vec3::Z, Vec3::NEG_Y],
];
const EAST: usize = 4;
const WEST: usize = 5;

impl Cube {
    /// Corners once inflated.
    pub fn bounds(&self) -> (Vec3, Vec3) {
        (self.min - self.inflate, self.max + self.inflate)
    }
}

impl Rig {
    /// Every visible face; those of flat cubes that have no surface are left out.
    pub fn quads(&self) -> impl Iterator<Item = RigQuad> {
        let texture = Vec2::new(self.texture_size.0 as f32, self.texture_size.1 as f32);
        self.cubes.iter().flat_map(move |cube| {
            let mut rects = unfold(cube.uv, cube.size);
            if cube.mirror {
                rects.swap(EAST, WEST);
            }
            (FACES.iter().zip(rects))
                .filter(|(_, rect)| rect.width > 0 && rect.height > 0)
                .map(move |(face, rect)| quad(cube, face, rect, texture))
        })
    }
}

fn quad(cube: &Cube, &[normal, right, down]: &[Vec3; 3], rect: Rect, texture: Vec2) -> RigQuad {
    let (min, max) = cube.bounds();
    let (center, half) = ((min + max) / 2.0, (max - min) / 2.0);
    let origin = Vec2::new(rect.x as f32, rect.y as f32);
    let size = Vec2::new(rect.width as f32, rect.height as f32);
    let corner = |x: f32, y: f32| {
        let position = center + half * (normal + right * x + down * y);
        let across = if cube.mirror { -x } else { x };
        let place = Vec2::new(across + 1.0, y + 1.0) / 2.0;
        (position, (origin + size * place) / texture)
    };
    RigQuad {
        bone: cube.bone,
        normal,
        corners: [
            corner(-1.0, -1.0),
            corner(-1.0, 1.0),
            corner(1.0, 1.0),
            corner(1.0, -1.0),
        ],
    }
}
