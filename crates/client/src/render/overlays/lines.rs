use crate::render::depth::DEPTH_FORMAT;
use glam::Vec3;

/// One end of a line: its place relative to the camera, and its colour.
#[repr(C)]
#[derive(Debug, Clone, Copy, PartialEq, bytemuck::Pod, bytemuck::Zeroable)]
pub struct LineEnd {
    pub at: [f32; 3],
    pub color: [u8; 4],
}

impl LineEnd {
    pub fn new(at: Vec3, color: [u8; 4]) -> Self {
        let at = at.to_array();
        Self { at, color }
    }
}

/// Thin lines over the world.
pub struct LinePipeline {
    pipeline: wgpu::RenderPipeline,
    vertices: wgpu::Buffer,
    /// Lines drawn at most.
    most: usize,
}

impl LinePipeline {
    pub fn new(
        device: &wgpu::Device,
        color_format: wgpu::TextureFormat,
        camera_layout: &wgpu::BindGroupLayout,
        (hidden, most): (wgpu::CompareFunction, usize),
    ) -> Self {
        let shader = crate::render::shaders::module(device, "line.wgsl");
        let layout = device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
            label: Some("line layout"),
            bind_group_layouts: &[Some(camera_layout)],
            immediate_size: 0,
        });
        let pipeline = device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
            label: Some("lines"),
            layout: Some(&layout),
            vertex: wgpu::VertexState {
                module: &shader,
                entry_point: Some("vs_main"),
                buffers: &[Some(wgpu::VertexBufferLayout {
                    array_stride: size_of::<LineEnd>() as u64,
                    step_mode: wgpu::VertexStepMode::Vertex,
                    attributes: &wgpu::vertex_attr_array![0 => Float32x3, 1 => Unorm8x4],
                })],
                compilation_options: Default::default(),
            },
            primitive: wgpu::PrimitiveState {
                topology: wgpu::PrimitiveTopology::LineList,
                ..Default::default()
            },
            depth_stencil: Some(wgpu::DepthStencilState {
                format: DEPTH_FORMAT,
                depth_write_enabled: Some(false),
                depth_compare: Some(hidden),
                stencil: Default::default(),
                bias: Default::default(),
            }),
            multisample: Default::default(),
            fragment: Some(wgpu::FragmentState {
                module: &shader,
                entry_point: Some("fs_main"),
                targets: &[Some(wgpu::ColorTargetState {
                    format: color_format,
                    blend: Some(wgpu::BlendState::ALPHA_BLENDING),
                    write_mask: wgpu::ColorWrites::ALL,
                })],
                compilation_options: Default::default(),
            }),
            multiview_mask: None,
            cache: None,
        });
        let vertices = device.create_buffer(&wgpu::BufferDescriptor {
            label: Some("line ends"),
            size: (most * 2 * size_of::<LineEnd>()) as u64,
            usage: wgpu::BufferUsages::VERTEX | wgpu::BufferUsages::COPY_DST,
            mapped_at_creation: false,
        });
        Self {
            pipeline,
            vertices,
            most,
        }
    }

    /// The camera bind group must be set.
    pub fn draw(&self, queue: &wgpu::Queue, pass: &mut wgpu::RenderPass<'_>, ends: &[LineEnd]) {
        let ends = &ends[..ends.len().min(self.most * 2)];
        if ends.is_empty() {
            return;
        }
        queue.write_buffer(&self.vertices, 0, bytemuck::cast_slice(ends));
        pass.set_pipeline(&self.pipeline);
        pass.set_vertex_buffer(0, self.vertices.slice(..));
        pass.draw(0..ends.len() as u32, 0..1);
    }
}
