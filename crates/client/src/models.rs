//! Entity models: boxes from the pack turned into textured quads once, then placed,
//! turned and moved around the camera every frame.

use bytemuck::{Pod, Zeroable};
use glam::{DVec3, Vec2, Vec3};
use std::collections::BTreeMap;
use strata_core::content::{Content, EntityTypeId, ItemId, ItemKind, ModelBox, Paint, RenderKind};
use strata_core::light::{MAX_LIGHT, PackedLight};
use strata_core::shape::{Shape, UNIT};

/// Light of each face (up, down, north, south, east, west), like blocks.
const SHADES: [f32; 6] = [1.0, 0.5, 0.8, 0.8, 0.6, 0.6];
const SIXTEENTH: f32 = 1.0 / 16.0;
/// Items on the ground: a block's item is a cube this wide (in sixteenths), another
/// item a picture this wide and one sixteenth thick.
const DROPPED_SIZE: i32 = 4;

/// A model vertex, relative to the camera.
#[repr(C)]
#[derive(Debug, Clone, Copy, PartialEq, Pod, Zeroable)]
pub struct ModelVertex {
    pub position: [f32; 3],
    pub uv: [f32; 2],
    pub layer: u32,
    pub shade: f32,
    /// Sky and block light of the entity's cell, 0 to 1.
    pub light: [f32; 2],
    /// Colour factors (`Tint`), then 1 when pixels with alpha 254 keep their colour.
    pub tint: [u8; 4],
}

impl ModelVertex {
    pub const NEUTRAL: [u8; 4] = [128, 128, 128, 0];

    pub const LAYOUT: wgpu::VertexBufferLayout<'static> = wgpu::VertexBufferLayout {
        array_stride: std::mem::size_of::<Self>() as wgpu::BufferAddress,
        step_mode: wgpu::VertexStepMode::Vertex,
        attributes: &wgpu::vertex_attr_array![0 => Float32x3, 1 => Float32x2, 2 => Uint32, 3 => Float32, 4 => Float32x2, 5 => Uint8x4],
    };
}

/// Where an entity is drawn this frame.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ModelPose {
    pub position: DVec3,
    /// Radians, 0 = north (-Z).
    pub yaw: f32,
}

#[derive(Debug, Clone, Copy)]
struct Corner {
    position: Vec3,
    uv: Vec2,
    shade: f32,
    layer: u32,
}

#[derive(Debug, Clone, Default)]
struct ModelMesh {
    /// Two triangles per quad, in model space (blocks).
    corners: Vec<Corner>,
    /// Farthest corner from the origin, for culling whatever the yaw.
    radius: f32,
    /// The colour of a painted item.
    paint: Option<Paint>,
}

/// What is drawn: an entity's own model, or an item lying on the ground, laid on a shelf
/// or planted in a pot.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ModelKind {
    Entity(EntityTypeId),
    Item(ItemId),
    Shown(ItemId),
    Potted(ItemId),
}

/// Items on shelves are a little larger than those on the ground.
const SHOWN_SCALE: f32 = 1.25;
/// Width of a potted plant's crossed planes, and of a thicker one (a cactus).
const POTTED_PLANT: f32 = 10.0 * SIXTEENTH;
const POTTED_BLOCK: f32 = 5.0 * SIXTEENTH;

/// The models of every entity type and of every item on the ground.
#[derive(Debug, Clone, Default)]
pub struct ModelLibrary {
    meshes: Vec<ModelMesh>,
    items: Vec<ModelMesh>,
    potted: BTreeMap<ItemId, ModelMesh>,
}

impl ModelLibrary {
    pub fn from_content(content: &Content) -> Self {
        let meshes = content
            .entities
            .iter()
            .map(|(_, _, entity)| {
                let layers = [u32::from(entity.texture.0); 6];
                match entity.boxes.as_slice() {
                    [orb] if entity.xp_orb.is_some() => centred_picture(orb, layers),
                    boxes => mesh(boxes, layers, 1.0),
                }
            })
            .collect();
        let items = content
            .items
            .iter()
            .map(|(_, _, item)| ModelMesh {
                paint: item.paint,
                ..item_mesh(content, item.kind)
            })
            .collect();
        let potted = (content.potted_plants().iter())
            .filter_map(|&item| Some((item, potted_mesh(content, content.items.get(item)?.kind))))
            .collect();
        Self {
            meshes,
            items,
            potted,
        }
    }

    fn mesh(&self, kind: ModelKind) -> Option<&ModelMesh> {
        match kind {
            ModelKind::Entity(kind) => self.meshes.get(usize::from(kind.0)),
            ModelKind::Potted(item) => self.potted.get(&item),
            ModelKind::Item(item) | ModelKind::Shown(item) => self.items.get(usize::from(item.0)),
        }
    }

    /// Radius of the sphere around the origin that holds the model.
    pub fn radius(&self, kind: ModelKind) -> Option<f32> {
        (self.mesh(kind)).map(|mesh| mesh.radius * scale_of(kind))
    }

    /// Appends the triangles of `kind` at `pose`, lit by `light`, relative to `camera`.
    pub fn place(
        &self,
        (kind, pose, light): (ModelKind, ModelPose, PackedLight),
        camera: DVec3,
        out: &mut Vec<ModelVertex>,
    ) {
        let max = f32::from(MAX_LIGHT);
        let light = [light.sky(), light.block()].map(|level| f32::from(level) / max);
        let Some(mesh) = self.mesh(kind) else {
            return;
        };
        let origin = (pose.position - camera).as_vec3();
        let scale = scale_of(kind);
        let tint = mesh.paint.map_or(ModelVertex::NEUTRAL, tint_of);
        let (sin, cos) = pose.yaw.sin_cos();
        out.extend(mesh.corners.iter().map(|corner| {
            let p = corner.position * scale;
            // Turns the model's front (-Z) towards the yaw: (0, -1) → (sin, -cos).
            let turned = Vec3::new(p.x * cos - p.z * sin, p.y, p.x * sin + p.z * cos);
            ModelVertex {
                position: (origin + turned).to_array(),
                uv: corner.uv.to_array(),
                layer: corner.layer,
                shade: corner.shade,
                light,
                tint,
            }
        }));
    }
}

/// `paint` as vertices carry it.
pub fn tint_of(paint: Paint) -> [u8; 4] {
    let [r, g, b] = paint.tint.0;
    [r, g, b, u8::from(paint.masked)]
}

fn scale_of(kind: ModelKind) -> f32 {
    match kind {
        ModelKind::Shown(_) => SHOWN_SCALE,
        _ => 1.0,
    }
}

/// A plant in its pot: two crossed planes, or a small block for one that is not flat.
fn potted_mesh(content: &Content, kind: ItemKind) -> ModelMesh {
    let ItemKind::Block(id) = kind else {
        return item_mesh(content, kind);
    };
    let Some(block) = content.blocks.get(id) else {
        return ModelMesh::default();
    };
    let layers = block.faces.map(|face| u32::from(face.0));
    if block.render != RenderKind::Cross {
        let half = POTTED_BLOCK / 2.0;
        let stem = (
            Vec3::new(-half, 0.0, -half),
            Vec3::new(half, POTTED_PLANT, half),
        );
        return mesh_between(&[stem], layers, 1.0);
    }
    let half = POTTED_PLANT / 2.0 * std::f32::consts::FRAC_1_SQRT_2;
    let plane = |z: f32| {
        let corner = |side: f32, up: f32| Corner {
            position: Vec3::new(side * half, up * POTTED_PLANT, side * z * half),
            uv: Vec2::new(0.5 + side * 0.5, 1.0 - up),
            shade: 1.0,
            layer: layers[2],
        };
        let quad = [(-1.0, 0.0), (1.0, 0.0), (1.0, 1.0), (-1.0, 1.0)];
        [0, 1, 2, 0, 2, 3].map(|i: usize| corner(quad[i].0, quad[i].1))
    };
    ModelMesh {
        corners: [plane(1.0), plane(-1.0)].concat(),
        radius: POTTED_PLANT * 1.2,
        paint: None,
    }
}

/// A small copy of the block with its faces, or a thin picture of the item.
fn item_mesh(content: &Content, kind: ItemKind) -> ModelMesh {
    let half = DROPPED_SIZE / 2;
    let icon = match kind {
        ItemKind::Block(block) => content.blocks.get(block).and_then(|b| b.flat_icon()),
        ItemKind::Flat(_) => None,
    };
    let (boxes, layers): (Vec<_>, _) = match icon.map_or(kind, ItemKind::Flat) {
        ItemKind::Block(block) => {
            let block = content.blocks.get(block);
            let faces = block.map_or([0; 6], |b| b.faces.map(|f| u32::from(f.0)));
            let shape = block.map_or(Shape::Full, |b| b.item_shape());
            let corner = |c: [u8; 3]| {
                let [x, y, z] = c.map(|c| f32::from(c) / f32::from(UNIT));
                Vec3::new(x - 0.5, y, z - 0.5) * DROPPED_SIZE as f32 * SIXTEENTH
            };
            let boxes = shape.boxes().iter().map(|b| (corner(b.min), corner(b.max)));
            (boxes.collect(), faces)
        }
        ItemKind::Flat(texture) => {
            let picture = ModelBox {
                from: (-half, 0, 0),
                to: (half, DROPPED_SIZE, 1),
            };
            return thin_picture(&picture, u32::from(texture.0));
        }
    };
    mesh_between(&boxes, layers, 16.0 / DROPPED_SIZE as f32)
}

/// The front and the back of a thin box, each with the whole picture: its edges would
/// only show stray slices of it.
fn thin_picture(model_box: &ModelBox, layer: u32) -> ModelMesh {
    let mut picture = mesh(
        std::slice::from_ref(model_box),
        [layer; 6],
        16.0 / DROPPED_SIZE as f32,
    );
    picture.corners = picture.corners[12..24].to_vec();
    for corner in &mut picture.corners {
        corner.uv.x += 0.5;
    }
    picture
}

/// A small box with the whole picture centred on each face (an experience orb), instead
/// of a window on a texture repeated every block.
fn centred_picture(model_box: &ModelBox, layers: [u32; 6]) -> ModelMesh {
    let width = (model_box.to.0 - model_box.from.0).max(1);
    let mut picture = mesh(std::slice::from_ref(model_box), layers, 16.0 / width as f32);
    for (index, corner) in picture.corners.iter_mut().enumerate() {
        let flat = index / 6 < 2;
        corner.uv += Vec2::new(0.5, if flat { 0.5 } else { 0.0 });
    }
    picture
}

/// `layers` by face; `uv_scale` repeats the texture (1: once per block).
fn mesh(boxes: &[ModelBox], layers: [u32; 6], uv_scale: f32) -> ModelMesh {
    let boxes: Vec<_> = boxes.iter().map(corners_of).collect();
    mesh_between(&boxes, layers, uv_scale)
}

fn corners_of(model_box: &ModelBox) -> (Vec3, Vec3) {
    let corner = |(x, y, z): (i32, i32, i32)| Vec3::new(x as f32, y as f32, z as f32) * SIXTEENTH;
    (corner(model_box.from), corner(model_box.to))
}

/// `mesh` between corners in blocks.
fn mesh_between(boxes: &[(Vec3, Vec3)], layers: [u32; 6], uv_scale: f32) -> ModelMesh {
    let mut corners = Vec::with_capacity(boxes.len() * 36);
    for &(min, max) in boxes {
        for (face, quad) in box_faces(min, max).into_iter().enumerate() {
            let shade = SHADES[face];
            let corner = |i: usize| Corner {
                position: quad[i].0,
                uv: quad[i].1 * uv_scale,
                shade,
                layer: layers[face],
            };
            corners.extend([0, 1, 2, 0, 2, 3].map(corner));
        }
    }
    let radius = corners
        .iter()
        .map(|c| c.position.length())
        .fold(0.0, f32::max);
    ModelMesh {
        corners,
        radius,
        paint: None,
    }
}

/// The six faces of a box (in `Face` order), each as four corners with texture
/// coordinates: one texture repeat per block, `v` growing downwards on the sides.
fn box_faces(a: Vec3, b: Vec3) -> [[(Vec3, Vec2); 4]; 6] {
    let side = |x: f32, y: f32, z: f32, u: f32| (Vec3::new(x, y, z), Vec2::new(u, -y));
    [
        flat(a, b, b.y),
        flat(a, b, a.y),
        [
            side(a.x, a.y, a.z, -a.x),
            side(b.x, a.y, a.z, -b.x),
            side(b.x, b.y, a.z, -b.x),
            side(a.x, b.y, a.z, -a.x),
        ],
        [
            side(a.x, a.y, b.z, a.x),
            side(b.x, a.y, b.z, b.x),
            side(b.x, b.y, b.z, b.x),
            side(a.x, b.y, b.z, a.x),
        ],
        [
            side(b.x, a.y, a.z, a.z),
            side(b.x, a.y, b.z, b.z),
            side(b.x, b.y, b.z, b.z),
            side(b.x, b.y, a.z, a.z),
        ],
        [
            side(a.x, a.y, a.z, -a.z),
            side(a.x, a.y, b.z, -b.z),
            side(a.x, b.y, b.z, -b.z),
            side(a.x, b.y, a.z, -a.z),
        ],
    ]
}

/// A horizontal face at height `y`, textured by its x and z.
fn flat(a: Vec3, b: Vec3, y: f32) -> [(Vec3, Vec2); 4] {
    [(a.x, a.z), (b.x, a.z), (b.x, b.z), (a.x, b.z)]
        .map(|(x, z)| (Vec3::new(x, y, z), Vec2::new(x, z)))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn library() -> ModelLibrary {
        let boxes = [ModelBox {
            from: (-8, 0, -16),
            to: (8, 8, 0),
        }];
        ModelLibrary {
            meshes: vec![mesh(&boxes, [3; 6], 1.0)],
            ..ModelLibrary::default()
        }
    }

    #[test]
    fn a_picture_is_whole_on_both_sides() {
        let picture = ModelBox {
            from: (-2, 0, 0),
            to: (2, 4, 1),
        };
        let mesh = thin_picture(&picture, 3);
        assert_eq!(mesh.corners.len(), 12);
        for corner in &mesh.corners {
            assert!((0.0..=1.0).contains(&corner.uv.x), "{:?}", corner.uv);
            assert!((-1.0..=0.0).contains(&corner.uv.y), "{:?}", corner.uv);
        }
    }

    #[test]
    fn a_box_gives_six_quads_and_turns_with_the_yaw() {
        let models = library();
        let pose = ModelPose {
            position: DVec3::new(10.0, 64.0, 10.0),
            yaw: std::f32::consts::FRAC_PI_2,
        };
        let mut out = Vec::new();
        models.place(
            (
                ModelKind::Entity(EntityTypeId(0)),
                pose,
                PackedLight::new(15, 3),
            ),
            DVec3::new(10.0, 60.0, 10.0),
            &mut out,
        );
        assert_eq!(out.len(), 36);
        let farthest_east = out.iter().map(|v| v.position[0]).fold(f32::MIN, f32::max);
        assert!(
            (farthest_east - 1.0).abs() < 1e-5,
            "the front now points east"
        );
        assert!(out.iter().all(|v| v.position[1] >= 4.0 && v.layer == 3));
        assert!(out.iter().all(|v| v.light == [1.0, 0.2]));
        assert!(
            models
                .radius(ModelKind::Entity(EntityTypeId(0)))
                .is_some_and(|r| r > 1.0)
        );
        assert!(models.radius(ModelKind::Entity(EntityTypeId(1))).is_none());
    }
}
