//! Pictures of a head, drawn from its model: its icon, and the pixels it breaks into.

use crate::rig::{Dressed, Rig, draw};
use crate::texture::{BASE_SIZE, Rgba, RgbaImage};
use glam::{Affine3A, Mat3A, Vec2, Vec3, Vec3A};

/// Degrees it is turned aside and seen from above.
const ASIDE: f32 = 30.0;
const ABOVE: f32 = 20.0;
/// Each pixel of an icon is the mean of so many squared.
const FINER: u32 = 8;

/// The head three quarters on, as large as the picture allows.
pub(super) fn icon((rig, skin): (&Rig, &RgbaImage)) -> RgbaImage {
    let turn = Mat3A::from_rotation_x(ABOVE.to_radians())
        * Mat3A::from_rotation_y((180.0 + ASIDE).to_radians());
    let pose = at_rest(rig);
    let corners = (rig.quads())
        .filter_map(|quad| Some((quad.corners, *pose.get(quad.bone)?)))
        .flat_map(|(corners, bone)| corners.map(|(point, _)| bone.transform_point3(point)));
    let side = BASE_SIZE * FINER;
    let fine = framed((rig, skin), turn, corners, side, |size| {
        Vec2::splat(side as f32 / size.max_element())
    });
    let mut icon = RgbaImage::new(BASE_SIZE, BASE_SIZE, Rgba([0; 4]));
    for y in 0..BASE_SIZE {
        for x in 0..BASE_SIZE {
            icon.set(x, y, mean(&fine, x * FINER, y * FINER));
        }
    }
    icon
}

/// The front of the head stretched over a whole texture.
pub(super) fn face((rig, skin): (&Rig, &RgbaImage)) -> RgbaImage {
    let turn = Mat3A::from_rotation_y(180_f32.to_radians());
    let bounds = (at_rest(rig).first()).and_then(|placed| rig.bounds_of(0, *placed));
    let corners = bounds.into_iter().flat_map(|(min, max)| [min, max]);
    framed((rig, skin), turn, corners, BASE_SIZE, |size| {
        Vec2::splat(BASE_SIZE as f32) / size
    })
}

fn at_rest(rig: &Rig) -> Vec<Affine3A> {
    let mut pose = Vec::new();
    rig.rest_pose(&mut pose);
    pose
}

/// Drawn once turned by `turn`, `corners` in the middle of a square of `side` pixels;
/// `scale` gives the pixels per block from their size.
fn framed(
    (rig, skin): (&Rig, &RgbaImage),
    turn: Mat3A,
    corners: impl Iterator<Item = Vec3>,
    side: u32,
    scale: impl Fn(Vec2) -> Vec2,
) -> RgbaImage {
    let seen = corners.map(|corner| (turn * Vec3A::from(corner)).truncate());
    let (low, high) = seen.fold((Vec2::MAX, Vec2::MIN), |(low, high), corner| {
        (low.min(corner), high.max(corner))
    });
    let scale = scale((high - low).max(Vec2::splat(1e-3)));
    let (middle, center) = ((low + high) / 2.0, side as f32 / 2.0);
    let view = Affine3A {
        matrix3: Mat3A::from_diagonal(Vec3::new(scale.x, -scale.y, 1.0)) * turn,
        translation: Vec3A::new(
            center - middle.x * scale.x,
            center + middle.y * scale.y,
            0.0,
        ),
    };
    let pose = at_rest(rig);
    let model = Dressed {
        rig,
        skin,
        pose: &pose,
        tint: [1.0; 3],
    };
    draw(&[model], view, (side, side))
}

/// The mean of the square of `FINER` pixels at (`x`, `y`), either drawn or clear.
fn mean(fine: &RgbaImage, x: u32, y: u32) -> Rgba {
    let mut sum = [0; 3];
    let mut drawn = 0;
    for (dx, dy) in (0..FINER).flat_map(|dy| (0..FINER).map(move |dx| (dx, dy))) {
        let Rgba([r, g, b, a]) = fine.get(x + dx, y + dy);
        if a >= 128 {
            drawn += 1;
            sum = [
                sum[0] + u32::from(r),
                sum[1] + u32::from(g),
                sum[2] + u32::from(b),
            ];
        }
    }
    if drawn * 2 < FINER * FINER {
        return Rgba([0; 4]);
    }
    let [r, g, b] = sum.map(|channel| (channel / drawn) as u8);
    Rgba([r, g, b, 255])
}
