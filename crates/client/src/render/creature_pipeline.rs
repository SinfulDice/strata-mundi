//! Draws the creatures of a `CreatureFrame`: the models are on the card once and for all,
//! each image sends the matrices of the bones and one instance per creature.

use super::Gpu;
use super::block_pipeline::BlockPipeline;
use super::creature_mesh::{CreatureVertex, RigMeshes, load_meshes};
use super::depth::DEPTH_FORMAT;
use super::mesh::StreamBuffer;
use super::skin_atlas::{CustomPlace, SkinAtlas};
use crate::creatures::{BoneRows, CreatureFrame, CreatureInstance, Layer, MAX_BONES_DRAWN};
use strata_core::content::{Content, SkinId};
use strata_core::texture::RgbaImage;

pub struct CreaturePipeline {
    /// The creatures of this image; filled by the caller, its memory kept between images.
    pub frame: CreatureFrame,
    pipeline: wgpu::RenderPipeline,
    layout: wgpu::BindGroupLayout,
    bones: wgpu::Buffer,
    instances: StreamBuffer,
    models: Option<Models>,
}

/// What the packs define.
struct Models {
    meshes: RigMeshes,
    group: wgpu::BindGroup,
    skins: wgpu::Texture,
    custom: CustomPlace,
}

const INSTANCE_LAYOUT: wgpu::VertexBufferLayout<'static> = wgpu::VertexBufferLayout {
    array_stride: std::mem::size_of::<CreatureInstance>() as wgpu::BufferAddress,
    step_mode: wgpu::VertexStepMode::Instance,
    attributes: &wgpu::vertex_attr_array![
        4 => Float32x3, 5 => Uint32, 6 => Float32x2, 7 => Float32x2, 8 => Float32x4,
        9 => Float32, 10 => Float32, 11 => Float32x3
    ],
};

impl CreaturePipeline {
    pub fn new(
        device: &wgpu::Device,
        color_format: wgpu::TextureFormat,
        camera_layout: &wgpu::BindGroupLayout,
        texture_layout: &wgpu::BindGroupLayout,
    ) -> Self {
        let layout = creature_layout(device);
        let shader = super::shaders::module(device, "creature.wgsl");
        let pipeline_layout = device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
            label: Some("creature layout"),
            bind_group_layouts: &[Some(camera_layout), Some(texture_layout), Some(&layout)],
            immediate_size: 0,
        });
        let pipeline = device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
            label: Some("creatures"),
            layout: Some(&pipeline_layout),
            vertex: wgpu::VertexState {
                module: &shader,
                entry_point: Some("vs_main"),
                buffers: &[Some(CreatureVertex::LAYOUT), Some(INSTANCE_LAYOUT)],
                compilation_options: Default::default(),
            },
            primitive: wgpu::PrimitiveState {
                cull_mode: Some(wgpu::Face::Back),
                ..Default::default()
            },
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
            frame: CreatureFrame::default(),
            pipeline,
            layout,
            // At its largest from the start, so its binding never changes.
            bones: device.create_buffer(&wgpu::BufferDescriptor {
                label: Some("creature bones"),
                size: (MAX_BONES_DRAWN * std::mem::size_of::<BoneRows>()) as u64,
                usage: wgpu::BufferUsages::STORAGE | wgpu::BufferUsages::COPY_DST,
                mapped_at_creation: false,
            }),
            instances: StreamBuffer::new("creature instances", wgpu::BufferUsages::VERTEX),
            models: None,
        }
    }

    /// The rigs and skins of `content`; `max_texture_size` as in the graphics settings.
    /// Nothing changes if the card refuses them. Forgets the custom skin.
    pub fn load(
        &mut self,
        gpu: &Gpu,
        content: &Content,
        max_texture_size: u32,
    ) -> Result<(), wgpu::Error> {
        let max_side = gpu.device.limits().max_texture_dimension_2d;
        let atlas = SkinAtlas::new(content, max_texture_size, max_side);
        let models = gpu.guarded(|| {
            let meshes = load_meshes(gpu, content)?;
            let skins = skin_texture(gpu, &atlas);
            Some(Models {
                meshes,
                group: self.group(&gpu.device, &skins),
                skins,
                custom: atlas.custom,
            })
        })?;
        self.models = models;
        self.frame.clear();
        self.frame.custom_skin = None;
        self.frame.skins = atlas.places;
        Ok(())
    }

    /// Shows a picture chosen while playing: `frame.custom_skin` is then its skin. One
    /// larger than a pack's skins may be is refused. `None`: back to that of the packs.
    pub fn set_custom_skin(&mut self, gpu: &Gpu, image: Option<&RgbaImage>) {
        self.frame.custom_skin = None;
        let (Some(models), Some(image)) = (&self.models, image) else {
            return;
        };
        if let Some(place) = models.custom.place_of(image) {
            let last = self.frame.skins.len().saturating_sub(1);
            self.frame.skins.truncate(last);
            self.frame.skins.push(place);
            self.frame.custom_skin = u16::try_from(last).ok().map(SkinId);
            write_skin(gpu, &models.skins, image, models.custom.corner);
        }
    }

    fn group(&self, device: &wgpu::Device, texture: &wgpu::Texture) -> wgpu::BindGroup {
        let view = texture.create_view(&Default::default());
        let sampler = device.create_sampler(&wgpu::SamplerDescriptor {
            label: Some("skin sampler"),
            ..Default::default()
        });
        device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: Some("creatures"),
            layout: &self.layout,
            entries: &[
                wgpu::BindGroupEntry {
                    binding: 0,
                    resource: self.bones.as_entire_binding(),
                },
                wgpu::BindGroupEntry {
                    binding: 1,
                    resource: wgpu::BindingResource::TextureView(&view),
                },
                wgpu::BindGroupEntry {
                    binding: 2,
                    resource: wgpu::BindingResource::Sampler(&sampler),
                },
            ],
        })
    }

    /// Sends this image's creatures; call before the render pass begins.
    pub(super) fn prepare(&mut self, gpu: &Gpu) {
        if self.frame.instances.is_empty() {
            return;
        }
        // The frame never holds more bones than the buffer.
        gpu.queue
            .write_buffer(&self.bones, 0, bytemuck::cast_slice(&self.frame.bones));
        self.instances
            .write(gpu, bytemuck::cast_slice(&self.frame.instances));
    }

    pub(super) fn draw(
        &self,
        pass: &mut wgpu::RenderPass<'_>,
        blocks: &BlockPipeline,
        layer: Layer,
    ) {
        let instances = self.instances.buffer();
        let (Some(models), Some(instances)) = (&self.models, instances) else {
            return;
        };
        let mut batches = (self.frame.batches.iter())
            .filter(|batch| batch.layer == layer)
            .peekable();
        if batches.peek().is_none() {
            return;
        }
        pass.set_pipeline(&self.pipeline);
        blocks.set_layer(pass, layer);
        pass.set_bind_group(2, &models.group, &[]);
        models.meshes.bind(pass);
        pass.set_vertex_buffer(1, instances.slice(..));
        for batch in batches {
            if let Some(indices) = models.meshes.indices_of(batch.rig) {
                pass.draw_indexed(indices, 0, batch.instances.clone());
            }
        }
    }
}

/// Each skin goes straight to its place: the whole picture never exists in memory.
fn skin_texture(gpu: &Gpu, atlas: &SkinAtlas<'_>) -> wgpu::Texture {
    let texture = gpu.device.create_texture(&wgpu::TextureDescriptor {
        label: Some("skins"),
        size: wgpu::Extent3d {
            width: atlas.size.0,
            height: atlas.size.1,
            depth_or_array_layers: 1,
        },
        mip_level_count: 1,
        sample_count: 1,
        dimension: wgpu::TextureDimension::D2,
        format: wgpu::TextureFormat::Rgba8UnormSrgb,
        usage: wgpu::TextureUsages::TEXTURE_BINDING | wgpu::TextureUsages::COPY_DST,
        view_formats: &[],
    });
    for (image, corner) in &atlas.pictures {
        write_skin(gpu, &texture, image, *corner);
    }
    texture
}

fn write_skin(gpu: &Gpu, texture: &wgpu::Texture, image: &RgbaImage, (x, y): (u32, u32)) {
    super::texture_array::upload(&gpu.queue, texture, image, 0, wgpu::Origin3d { x, y, z: 0 });
}

fn creature_layout(device: &wgpu::Device) -> wgpu::BindGroupLayout {
    let entry = |binding, visibility, ty| wgpu::BindGroupLayoutEntry {
        binding,
        visibility,
        ty,
        count: None,
    };
    let bones = wgpu::BindingType::Buffer {
        ty: wgpu::BufferBindingType::Storage { read_only: true },
        has_dynamic_offset: false,
        min_binding_size: None,
    };
    let skins = wgpu::BindingType::Texture {
        sample_type: wgpu::TextureSampleType::Float { filterable: true },
        view_dimension: wgpu::TextureViewDimension::D2,
        multisampled: false,
    };
    let sampler = wgpu::BindingType::Sampler(wgpu::SamplerBindingType::Filtering);
    device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
        label: Some("creature bindings"),
        entries: &[
            entry(0, wgpu::ShaderStages::VERTEX, bones),
            entry(1, wgpu::ShaderStages::FRAGMENT, skins),
            entry(2, wgpu::ShaderStages::FRAGMENT, sampler),
        ],
    })
}

#[cfg(test)]
#[path = "creature_pipeline_tests.rs"]
mod tests;
