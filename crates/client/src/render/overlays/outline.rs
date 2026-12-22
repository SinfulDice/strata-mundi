use crate::render::depth::DEPTH_FORMAT;
use glam::Vec3;

/// The edges of the aimed block (or a hammer's area), drawn as thin dark lines over
/// the world.
pub struct OutlinePipeline {
    pipeline: wgpu::RenderPipeline,
    vertices: wgpu::Buffer,
}

/// Slightly larger than the block so the lines are not hidden by its faces.
const GROW: f32 = 0.002;
/// More than any shape has.
const MAX_LINES: usize = 128;

impl OutlinePipeline {
    pub fn new(
        device: &wgpu::Device,
        color_format: wgpu::TextureFormat,
        camera_layout: &wgpu::BindGroupLayout,
    ) -> Self {
        let shader = crate::render::shaders::module(device, "outline.wgsl");
        let layout = device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
            label: Some("outline layout"),
            bind_group_layouts: &[Some(camera_layout)],
            immediate_size: 0,
        });
        let pipeline = device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
            label: Some("outline"),
            layout: Some(&layout),
            vertex: wgpu::VertexState {
                module: &shader,
                entry_point: Some("vs_main"),
                buffers: &[Some(wgpu::VertexBufferLayout {
                    array_stride: 12,
                    step_mode: wgpu::VertexStepMode::Vertex,
                    attributes: &wgpu::vertex_attr_array![0 => Float32x3],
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
                    blend: Some(wgpu::BlendState::ALPHA_BLENDING),
                    write_mask: wgpu::ColorWrites::ALL,
                })],
                compilation_options: Default::default(),
            }),
            multiview_mask: None,
            cache: None,
        });
        let vertices = device.create_buffer(&wgpu::BufferDescriptor {
            label: Some("outline vertices"),
            size: MAX_LINES as u64 * 24,
            usage: wgpu::BufferUsages::VERTEX | wgpu::BufferUsages::COPY_DST,
            mapped_at_creation: false,
        });
        Self { pipeline, vertices }
    }

    /// `lines` in blocks from `corner`, itself relative to the camera. The camera bind
    /// group must be set.
    pub fn draw(
        &self,
        queue: &wgpu::Queue,
        pass: &mut wgpu::RenderPass<'_>,
        corner: Vec3,
        lines: &[[Vec3; 2]],
    ) {
        let middle = Vec3::splat(0.5);
        let points: Vec<[f32; 3]> = (lines.iter().take(MAX_LINES).flatten())
            .map(|&p| corner + p + (p - middle).signum() * GROW)
            .map(|p| p.to_array())
            .collect();
        queue.write_buffer(&self.vertices, 0, bytemuck::cast_slice(&points));
        pass.set_pipeline(&self.pipeline);
        pass.set_vertex_buffer(0, self.vertices.slice(..));
        pass.draw(0..points.len() as u32, 0..1);
    }
}
