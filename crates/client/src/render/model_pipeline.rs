//! Draws entity models with the block textures and camera, in one draw call per frame,
//! and the writing on signs in another, sent to the card only when it changes.

use super::Gpu;
use super::block_pipeline::BlockPipeline;
use super::depth::DEPTH_FORMAT;
use super::frustum::Frustum;
use super::mesh::StreamBuffer;
use crate::banner_cloth::HungBanner;
use crate::camera::Camera;
use crate::creatures::Layer;
use crate::models::{ModelKind, ModelLibrary, ModelPlace, ModelVertex};
use crate::sign_ink::{SignInk, WrittenFace};
use glam::{Affine3A, DVec3, Vec3};
use strata_core::light::PackedLight;

pub struct ModelPipeline {
    pub library: ModelLibrary,
    /// Entities to draw this frame, with the light of their cell.
    pub entities: Vec<(ModelKind, ModelPlace, PackedLight)>,
    /// What the player holds, from their eyes (-Z ahead).
    pub in_hand: Vec<(ModelKind, Affine3A, PackedLight)>,
    /// The writing on signs, and those in view.
    pub ink: SignInk,
    pub signs: Vec<WrittenFace>,
    pub banners: Vec<HungBanner>,
    pipeline: wgpu::RenderPipeline,
    vertices: StreamBuffer,
    scratch: Vec<ModelVertex>,
    /// Vertices of the world, then those in hand.
    counts: [u32; 2],
    ink_vertices: StreamBuffer,
    /// Where the ink is from the camera.
    ink_origin: Vec3,
}

/// Bytes of the origin the vertices are placed around (`vec4<f32>`).
const ORIGIN_SIZE: u32 = 16;

impl ModelPipeline {
    pub fn new(
        device: &wgpu::Device,
        color_format: wgpu::TextureFormat,
        camera_layout: &wgpu::BindGroupLayout,
        texture_layout: &wgpu::BindGroupLayout,
    ) -> Self {
        let shader = super::shaders::module(device, "model.wgsl");
        let layout = device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
            label: Some("model layout"),
            bind_group_layouts: &[Some(camera_layout), Some(texture_layout)],
            immediate_size: ORIGIN_SIZE,
        });
        let pipeline = device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
            label: Some("models"),
            layout: Some(&layout),
            vertex: wgpu::VertexState {
                module: &shader,
                entry_point: Some("vs_main"),
                buffers: &[Some(ModelVertex::LAYOUT)],
                compilation_options: Default::default(),
            },
            // Faces of both windings are drawn: models are few and tiny.
            primitive: wgpu::PrimitiveState::default(),
            depth_stencil: Some(wgpu::DepthStencilState {
                format: DEPTH_FORMAT,
                depth_write_enabled: Some(true),
                depth_compare: Some(wgpu::CompareFunction::GreaterEqual),
                stencil: Default::default(),
                bias: Default::default(),
            }),
            multisample: Default::default(),
            fragment: Some(wgpu::FragmentState {
                module: &shader,
                entry_point: Some("fs_main"),
                targets: &[Some(wgpu::ColorTargetState {
                    format: color_format,
                    blend: None,
                    write_mask: wgpu::ColorWrites::ALL,
                })],
                compilation_options: Default::default(),
            }),
            multiview_mask: None,
            cache: None,
        });
        Self {
            library: ModelLibrary::default(),
            entities: Vec::new(),
            in_hand: Vec::new(),
            ink: SignInk::default(),
            signs: Vec::new(),
            banners: Vec::new(),
            pipeline,
            vertices: StreamBuffer::new("model vertices", wgpu::BufferUsages::VERTEX),
            scratch: Vec::new(),
            counts: [0; 2],
            ink_vertices: StreamBuffer::new("sign vertices", wgpu::BufferUsages::VERTEX),
            ink_origin: Vec3::ZERO,
        }
    }

    /// Places the visible models around the camera and uploads them; call before the
    /// render pass begins.
    pub(super) fn prepare(&mut self, gpu: &Gpu, camera: &Camera, frustum: &Frustum) {
        self.scratch.clear();
        for &(kind, place, light) in &self.entities {
            let Some(radius) = self.library.radius(kind) else {
                continue;
            };
            // `radius` is around the model's origin, wherever its matrix puts it.
            let radius = radius * place.matrix.matrix3.x_axis.length();
            let centre = camera.relative(place.origin) + Vec3::from(place.matrix.translation);
            if frustum.intersects_box(centre - radius, centre + radius) {
                self.library
                    .place((kind, place, light), camera.position, &mut self.scratch);
            }
        }
        let world = self.scratch.len();
        for &(kind, matrix, light) in &self.in_hand {
            let origin = DVec3::ZERO;
            let place = ModelPlace { origin, matrix };
            self.library
                .place((kind, place, light), origin, &mut self.scratch);
        }
        self.counts = [world, self.scratch.len() - world].map(|count| count as u32);
        if !self.scratch.is_empty() {
            self.vertices
                .write(gpu, bytemuck::cast_slice(&self.scratch));
        }
        if self.ink.refresh(&self.signs, &self.banners) && !self.ink.vertices().is_empty() {
            self.ink_vertices
                .write(gpu, bytemuck::cast_slice(self.ink.vertices()));
        }
        self.ink_origin = camera.relative(self.ink.anchor());
    }

    pub(super) fn draw_in_hand(&self, pass: &mut wgpu::RenderPass<'_>, blocks: &BlockPipeline) {
        let [world, in_hand] = self.counts;
        if let Some(buffer) = self.vertices.buffer().filter(|_| in_hand > 0) {
            pass.set_pipeline(&self.pipeline);
            blocks.set_layer(pass, Layer::View);
            pass.set_immediates(0, bytemuck::bytes_of(&[0.0_f32; 4]));
            pass.set_vertex_buffer(0, buffer.slice(..));
            pass.draw(world..world + in_hand, 0..1);
        }
    }

    pub(super) fn draw(&self, pass: &mut wgpu::RenderPass<'_>, blocks: &BlockPipeline) {
        let ink = self.ink.vertices().len() as u32;
        let drawn = [
            (&self.vertices, self.counts[0], Vec3::ZERO),
            (&self.ink_vertices, ink, self.ink_origin),
        ];
        for (vertices, count, origin) in drawn {
            let Some(buffer) = vertices.buffer().filter(|_| count > 0) else {
                continue;
            };
            pass.set_pipeline(&self.pipeline);
            blocks.set_groups(pass);
            pass.set_immediates(0, bytemuck::bytes_of(&origin.extend(0.0).to_array()));
            pass.set_vertex_buffer(0, buffer.slice(..));
            pass.draw(0..count, 0..1);
        }
    }
}
