//! The faces of every rig, sent to the card once.

use super::Gpu;
use bytemuck::{Pod, Zeroable};
use std::ops::Range;
use strata_core::content::{Content, RigId};
use strata_core::rig::Rig;

/// Part of a skin pixel the corners of a face are drawn inwards, so that rounding never
/// takes the pixel next to it.
const INSET: f32 = 0.02;

/// A corner of a cube in the model at rest.
#[repr(C)]
#[derive(Debug, Clone, Copy, PartialEq, Pod, Zeroable)]
pub(super) struct CreatureVertex {
    position: [f32; 3],
    normal: [f32; 3],
    uv: [f32; 2],
    bone: u32,
}

impl CreatureVertex {
    pub const LAYOUT: wgpu::VertexBufferLayout<'static> = wgpu::VertexBufferLayout {
        array_stride: std::mem::size_of::<Self>() as wgpu::BufferAddress,
        step_mode: wgpu::VertexStepMode::Vertex,
        attributes: &wgpu::vertex_attr_array![
            0 => Float32x3, 1 => Float32x3, 2 => Float32x2, 3 => Uint32
        ],
    };
}

pub(super) struct RigMeshes {
    vertices: wgpu::Buffer,
    indices: wgpu::Buffer,
    /// Where the faces of each rig are among the indices, by `RigId`.
    ranges: Vec<Range<u32>>,
}

impl RigMeshes {
    pub fn bind(&self, pass: &mut wgpu::RenderPass<'_>) {
        pass.set_vertex_buffer(0, self.vertices.slice(..));
        pass.set_index_buffer(self.indices.slice(..), wgpu::IndexFormat::Uint32);
    }

    pub fn indices_of(&self, rig: RigId) -> Option<Range<u32>> {
        self.ranges.get(usize::from(rig.0)).cloned()
    }
}

/// `None` without any rig.
pub(super) fn load_meshes(gpu: &Gpu, content: &Content) -> Option<RigMeshes> {
    let (mut vertices, mut indices) = (Vec::new(), Vec::new());
    let ranges = content.rigs.iter().map(|(_, _, rig)| {
        let start = indices.len() as u32;
        append(rig, &mut vertices, &mut indices);
        start..indices.len() as u32
    });
    let ranges: Vec<_> = ranges.collect();
    // Not `create_buffer_init`, which panics when the card refuses the buffer.
    let buffer = |label, contents: &[u8], usage| {
        let buffer = gpu.device.create_buffer(&wgpu::BufferDescriptor {
            label: Some(label),
            size: contents.len() as u64,
            usage: usage | wgpu::BufferUsages::COPY_DST,
            mapped_at_creation: false,
        });
        gpu.queue.write_buffer(&buffer, 0, contents);
        buffer
    };
    let (points, order) = (
        bytemuck::cast_slice(&vertices),
        bytemuck::cast_slice(&indices),
    );
    (!indices.is_empty()).then(|| RigMeshes {
        vertices: buffer("rig vertices", points, wgpu::BufferUsages::VERTEX),
        indices: buffer("rig indices", order, wgpu::BufferUsages::INDEX),
        ranges,
    })
}

fn append(rig: &Rig, vertices: &mut Vec<CreatureVertex>, indices: &mut Vec<u32>) {
    let (width, height) = rig.texture_size();
    let inset = glam::Vec2::new(INSET / width as f32, INSET / height as f32);
    for quad in rig.quads() {
        let first = vertices.len() as u32;
        let center = quad.corners.iter().map(|(_, uv)| *uv).sum::<glam::Vec2>() / 4.0;
        vertices.extend(quad.corners.map(|(position, uv)| CreatureVertex {
            position: position.to_array(),
            normal: quad.normal.to_array(),
            uv: (uv + (center - uv).signum() * inset).to_array(),
            bone: quad.bone as u32,
        }));
        indices.extend([0, 1, 2, 0, 2, 3].map(|corner| first + corner));
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::Path;
    use strata_core::pack::PackSet;

    #[test]
    fn faces_point_to_their_bones_and_stay_within_their_pixels() {
        let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../assets/packs");
        let packs = PackSet::discover(&dir, &mut Vec::new());
        let content = Content::load(&packs, &PackSet::default()).0;
        for (_, id, rig) in content.rigs.iter() {
            let (mut vertices, mut indices) = (Vec::new(), Vec::new());
            append(rig, &mut vertices, &mut indices);
            assert_eq!(vertices.len(), rig.quads().count() * 4, "{id}");
            assert_eq!(indices.len(), rig.quads().count() * 6);
            assert!(indices.iter().all(|&i| (i as usize) < vertices.len()));
            for (quad, drawn) in rig.quads().zip(vertices.chunks(4)) {
                for ((_, uv), vertex) in quad.corners.iter().zip(drawn) {
                    let moved = (glam::Vec2::from(vertex.uv) - *uv).abs();
                    assert!(moved.max_element() < 0.05 / 16.0);
                    assert!((vertex.bone as usize) < rig.bones.len());
                }
            }
        }
    }
}
