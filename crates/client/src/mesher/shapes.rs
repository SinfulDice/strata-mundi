//! Blocks that do not fill their cell (slabs, stairs, walls): the faces the greedy pass
//! leaves, one quad each. The whole sides of these blocks go through the greedy pass.

use super::greedy::{FaceFrame, MeshOptions, SectionMesh, Vec3i, add, faces_outward, frame};
use super::neighborhood::{BlockTable, MeshBlock, Neighborhood, SIZE};
use super::shading::{FaceShading, shade_face};
use super::vertex::PackedVertex;
use strata_core::content::{BlockId, Face, RenderKind, Tint};
use strata_core::light::PackedLight;
use strata_core::shape::{FaceRect, UNIT};

pub fn mesh_shapes(
    blocks: &Neighborhood,
    table: &BlockTable,
    options: MeshOptions,
    mesh: &mut SectionMesh,
) {
    if !blocks.contents().shaped {
        return;
    }
    let shading = options.shading();
    let frames = Face::ALL.map(frame);
    let size = SIZE as i32;
    let cells =
        (0..size).flat_map(|y| (0..size).flat_map(move |z| (0..size).map(move |x| [x, y, z])));
    for pos in cells {
        let id = blocks.get(pos[0], pos[1], pos[2]);
        let block = table.get(id);
        let drawn = !matches!(block.render, RenderKind::Invisible | RenderKind::Cross);
        if block.shape.is_full() || !drawn {
            continue;
        }
        let target = match block.render {
            RenderKind::Translucent => &mut mesh.translucent,
            _ => &mut mesh.opaque,
        };
        // Light and shade of each side, inside the cell and in front of it.
        let mut shades: [[Option<FaceShading>; 2]; 6] = [[None; 2]; 6];
        for rect in block.shape.faces() {
            let border = rect.on_border();
            if border && (rect.is_whole() || hidden(blocks, table, (pos, id), rect)) {
                continue;
            }
            let frame = &frames[rect.face.index()];
            let front = if border { add(pos, frame.normal) } else { pos };
            let shade = shades[rect.face.index()][usize::from(border)]
                .get_or_insert_with(|| shade_face(blocks, table, frame, front, shading));
            let paint = block.paint.map(|paint| (paint.tint, paint.masked));
            let tint = paint.or_else(|| {
                let tint = block.face_tint(rect.face)?;
                let cell = (pos[0], pos[2]);
                Some((blocks.tint(tint.kind(), cell, cell), tint.masked()))
            });
            let mut layer = block.faces[rect.face.index()];
            if block.varied && options.texture_variants {
                layer = table.variants().face_layer(blocks, (frame, pos), id, layer);
            }
            target.push_quad(quad((block, layer), pos, (rect, frame), shade, tint));
        }
    }
}

/// Whether the block in front of a side covers all of `rect`.
fn hidden(
    blocks: &Neighborhood,
    table: &BlockTable,
    (pos, id): (Vec3i, BlockId),
    rect: &FaceRect,
) -> bool {
    let (dx, dy, dz) = rect.face.offset();
    let neighbour = blocks.get(pos[0] + dx, pos[1] + dy, pos[2] + dz);
    let block = table.get(neighbour);
    let opaque = block.render == RenderKind::Opaque && block.fluid.is_none();
    let alike = neighbour == id && block.cull_same;
    (opaque || alike) && block.shape.hides(rect.face.opposite(), rect.rect)
}

fn quad(
    (block, layer): (&MeshBlock, u16),
    pos: Vec3i,
    (rect, frame): (&FaceRect, &FaceFrame),
    shade: &FaceShading,
    tint: Option<(Tint, bool)>,
) -> [PackedVertex; 4] {
    let unit = i32::from(UNIT);
    let face = rect.face.index();
    let n = frame.normal.map(i32::abs);
    let [a0, b0, a1, b1] = rect.rect.map(i32::from);
    let mut corners = [(a0, b0), (a1, b0), (a1, b1), (a0, b1)].map(|(a, b)| {
        let local: Vec3i =
            std::array::from_fn(|i| n[i] * i32::from(rect.depth) + frame.a[i] * a + frame.b[i] * b);
        (local, a, b)
    });
    if !faces_outward(corners.map(|c| c.0), frame.normal) {
        corners.reverse();
    }
    // The texture stays in line with that of a whole block.
    let along = |local: Vec3i, axis: Vec3i| {
        let c: i32 = (0..3).map(|i| local[i] * axis[i]).sum();
        if axis.iter().sum::<i32>() < 0 {
            unit + c
        } else {
            c
        }
    };
    corners.map(|(local, a, b)| {
        let (u, v) = (along(local, frame.right), along(local, frame.down));
        let uv = if block.turned[face] {
            [v, unit - u]
        } else {
            [u, v]
        };
        let (ao, light) = shade_at(shade, a, b);
        let position = std::array::from_fn(|i| (pos[i] * unit + local[i]) as u32);
        let (tint, masked) = tint.unwrap_or((Tint::NEUTRAL, false));
        PackedVertex::shaped(position, face, ao, uv.map(|c| c as u32), layer)
            .with_light(light)
            .with_tint(tint, masked)
    })
}

/// The shading of the cell's corners blended at `(a, b)`, in sixteenths.
fn shade_at(shade: &FaceShading, a: i32, b: i32) -> (u8, PackedLight) {
    let unit = i32::from(UNIT);
    // Same order as `CORNERS`.
    let weights = [
        (unit - a) * (unit - b),
        a * (unit - b),
        a * b,
        (unit - a) * b,
    ];
    let blend = |value: &dyn Fn(usize) -> u8| {
        let sum: i32 = (0..4).map(|i| weights[i] * i32::from(value(i))).sum();
        ((sum + unit * unit / 2) / (unit * unit)) as u8
    };
    let ao = blend(&|i| shade.ao[i]);
    let sky = blend(&|i| shade.light[i].sky());
    let glow = blend(&|i| shade.light[i].block());
    (ao, PackedLight::new(sky, glow))
}
