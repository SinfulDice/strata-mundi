use super::depth::DEPTH_FORMAT;
use super::texture_array::TextureArray;
use crate::creatures::Layer;
use crate::mesher::PackedVertex;
use bytemuck::{Pod, Zeroable};

#[repr(C)]
#[derive(Debug, Clone, Copy, Pod, Zeroable)]
pub struct CameraUniform {
    pub view_proj: [[f32; 4]; 4],
    /// x: ambient occlusion strength; y, z: fog start and end (blocks); w: fog on (1).
    pub options: [f32; 4],
    /// Sky color, linear (the fog color).
    pub sky: [f32; 4],
    /// x: seconds (wrapped); y: 1 with animated textures, 0 without; z: 1 = fog over the
    /// full distance (eyes in a liquid); w: 1 with random texture variants, 0 without.
    pub effects: [f32; 4],
    /// x: sky light factor (1 = day, lower at night); y: brightness (0-1); z: light of
    /// the darkest places.
    pub light: [f32; 4],
    /// A light held by the player: xyz its place relative to the camera, w its level
    /// (0: none).
    pub held: [f32; 4],
}

/// Per draw: the section origin relative to the camera (`vec4<f32>`), then in the world
/// (`vec4<i32>`, for the random texture variants).
pub const SECTION_IMMEDIATE_SIZE: u32 = 32;

/// The two passes of block rendering share bindings: opaque/cutout first, then translucent.
pub struct BlockPipeline {
    cutout: wgpu::RenderPipeline,
    translucent: wgpu::RenderPipeline,
    pub camera_layout: wgpu::BindGroupLayout,
    /// Of the world, then of what is before the eyes.
    cameras: [(wgpu::Buffer, wgpu::BindGroup); 2],
    pub texture_layout: wgpu::BindGroupLayout,
    texture_bind_group: wgpu::BindGroup,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BlockPass {
    Cutout,
    Translucent,
}

impl BlockPipeline {
    pub fn new(
        device: &wgpu::Device,
        color_format: wgpu::TextureFormat,
        textures: &TextureArray,
    ) -> Self {
        let camera_layout = uniform_layout(device);
        let texture_layout = texture_layout(device);
        let cameras = [0, 1].map(|_| camera_binding(device, &camera_layout));
        let texture_bind_group = texture_group(device, &texture_layout, textures);
        let layout = device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
            label: Some("block pipeline layout"),
            bind_group_layouts: &[Some(&camera_layout), Some(&texture_layout)],
            immediate_size: SECTION_IMMEDIATE_SIZE,
        });
        let shader = super::shaders::module(device, "block.wgsl");
        Self {
            cutout: create_pipeline(device, &layout, &shader, color_format, BlockPass::Cutout),
            translucent: create_pipeline(
                device,
                &layout,
                &shader,
                color_format,
                BlockPass::Translucent,
            ),
            camera_layout,
            cameras,
            texture_layout,
            texture_bind_group,
        }
    }

    pub fn set_textures(&mut self, device: &wgpu::Device, textures: &TextureArray) {
        self.texture_bind_group = texture_group(device, &self.texture_layout, textures);
    }

    pub fn write_camera(&self, queue: &wgpu::Queue, layer: Layer, camera: &CameraUniform) {
        let (buffer, _) = &self.cameras[layer as usize];
        queue.write_buffer(buffer, 0, bytemuck::bytes_of(camera));
    }

    pub fn bind(&self, pass: &mut wgpu::RenderPass<'_>, which: BlockPass) {
        pass.set_pipeline(match which {
            BlockPass::Cutout => &self.cutout,
            BlockPass::Translucent => &self.translucent,
        });
        self.set_groups(pass);
    }

    /// The camera and block textures, shared with the model pipeline.
    pub fn set_groups(&self, pass: &mut wgpu::RenderPass<'_>) {
        self.set_layer(pass, Layer::World);
    }

    pub fn set_layer(&self, pass: &mut wgpu::RenderPass<'_>, layer: Layer) {
        pass.set_bind_group(0, &self.cameras[layer as usize].1, &[]);
        pass.set_bind_group(1, &self.texture_bind_group, &[]);
    }

    /// `offset` is the section origin relative to the camera, `origin` in the world.
    pub fn set_section(pass: &mut wgpu::RenderPass<'_>, offset: glam::Vec3, origin: glam::IVec3) {
        pass.set_immediates(0, bytemuck::bytes_of(&offset.extend(0.0).to_array()));
        pass.set_immediates(16, bytemuck::bytes_of(&origin.extend(0).to_array()));
    }
}

fn create_pipeline(
    device: &wgpu::Device,
    layout: &wgpu::PipelineLayout,
    shader: &wgpu::ShaderModule,
    color_format: wgpu::TextureFormat,
    which: BlockPass,
) -> wgpu::RenderPipeline {
    let translucent = which == BlockPass::Translucent;
    device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
        label: Some(if translucent {
            "translucent blocks"
        } else {
            "cutout blocks"
        }),
        layout: Some(layout),
        vertex: wgpu::VertexState {
            module: shader,
            entry_point: Some("vs_main"),
            buffers: &[Some(PackedVertex::LAYOUT)],
            compilation_options: Default::default(),
        },
        // Translucent faces are two-sided: a water surface stays visible from below.
        primitive: wgpu::PrimitiveState {
            cull_mode: (!translucent).then_some(wgpu::Face::Back),
            ..Default::default()
        },
        depth_stencil: Some(wgpu::DepthStencilState {
            format: DEPTH_FORMAT,
            // Translucent surfaces are tested against the depth buffer but do not write it,
            // so water does not hide what is behind other water.
            depth_write_enabled: Some(!translucent),
            // Reverse-Z: far = 0, near = 1, for precision over long view distances.
            depth_compare: Some(wgpu::CompareFunction::GreaterEqual),
            stencil: Default::default(),
            bias: Default::default(),
        }),
        multisample: Default::default(),
        fragment: Some(wgpu::FragmentState {
            module: shader,
            entry_point: Some(if translucent {
                "fs_translucent"
            } else {
                "fs_cutout"
            }),
            targets: &[Some(wgpu::ColorTargetState {
                format: color_format,
                blend: translucent.then_some(wgpu::BlendState::ALPHA_BLENDING),
                write_mask: wgpu::ColorWrites::ALL,
            })],
            compilation_options: Default::default(),
        }),
        multiview_mask: None,
        cache: None,
    })
}

fn camera_binding(
    device: &wgpu::Device,
    layout: &wgpu::BindGroupLayout,
) -> (wgpu::Buffer, wgpu::BindGroup) {
    let buffer = device.create_buffer(&wgpu::BufferDescriptor {
        label: Some("camera uniform"),
        size: std::mem::size_of::<CameraUniform>() as u64,
        usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
        mapped_at_creation: false,
    });
    let group = device.create_bind_group(&wgpu::BindGroupDescriptor {
        label: Some("camera"),
        layout,
        entries: &[wgpu::BindGroupEntry {
            binding: 0,
            resource: buffer.as_entire_binding(),
        }],
    });
    (buffer, group)
}

fn uniform_layout(device: &wgpu::Device) -> wgpu::BindGroupLayout {
    device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
        label: Some("camera layout"),
        entries: &[wgpu::BindGroupLayoutEntry {
            binding: 0,
            visibility: wgpu::ShaderStages::VERTEX_FRAGMENT,
            ty: wgpu::BindingType::Buffer {
                ty: wgpu::BufferBindingType::Uniform,
                has_dynamic_offset: false,
                min_binding_size: None,
            },
            count: None,
        }],
    })
}

fn texture_layout(device: &wgpu::Device) -> wgpu::BindGroupLayout {
    device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
        label: Some("block texture layout"),
        entries: &[
            wgpu::BindGroupLayoutEntry {
                binding: 0,
                visibility: wgpu::ShaderStages::FRAGMENT,
                ty: wgpu::BindingType::Texture {
                    sample_type: wgpu::TextureSampleType::Float { filterable: true },
                    view_dimension: wgpu::TextureViewDimension::D2Array,
                    multisampled: false,
                },
                count: None,
            },
            wgpu::BindGroupLayoutEntry {
                binding: 1,
                visibility: wgpu::ShaderStages::FRAGMENT,
                ty: wgpu::BindingType::Sampler(wgpu::SamplerBindingType::Filtering),
                count: None,
            },
            wgpu::BindGroupLayoutEntry {
                binding: 2,
                visibility: wgpu::ShaderStages::VERTEX,
                ty: wgpu::BindingType::Buffer {
                    ty: wgpu::BufferBindingType::Storage { read_only: true },
                    has_dynamic_offset: false,
                    min_binding_size: None,
                },
                count: None,
            },
            wgpu::BindGroupLayoutEntry {
                binding: 3,
                visibility: wgpu::ShaderStages::FRAGMENT,
                ty: wgpu::BindingType::Buffer {
                    ty: wgpu::BufferBindingType::Storage { read_only: true },
                    has_dynamic_offset: false,
                    min_binding_size: None,
                },
                count: None,
            },
        ],
    })
}

fn texture_group(
    device: &wgpu::Device,
    layout: &wgpu::BindGroupLayout,
    textures: &TextureArray,
) -> wgpu::BindGroup {
    device.create_bind_group(&wgpu::BindGroupDescriptor {
        label: Some("block textures"),
        layout,
        entries: &[
            wgpu::BindGroupEntry {
                binding: 0,
                resource: wgpu::BindingResource::TextureView(&textures.view),
            },
            wgpu::BindGroupEntry {
                binding: 1,
                resource: wgpu::BindingResource::Sampler(&textures.sampler),
            },
            wgpu::BindGroupEntry {
                binding: 2,
                resource: textures.animations.as_entire_binding(),
            },
            wgpu::BindGroupEntry {
                binding: 3,
                resource: textures.variants.as_entire_binding(),
            },
        ],
    })
}
