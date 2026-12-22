//! What is drawn over the world's blocks: the outline of the aimed block and the cracks
//! of the blocks being broken.

mod cracks;
mod outline;

pub use cracks::{CrackDraw, MAX_CRACKS};

use super::Gpu;
use super::block_pipeline::BlockPipeline;
use crate::camera::Camera;
use cracks::CrackPipeline;
use glam::{DVec3, Vec3};
use outline::OutlinePipeline;
use strata_core::coords::BlockPos;
use strata_core::shape::Shape;

/// What the outline goes around.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Outline {
    /// Whole blocks, from the lowest to the highest (a hammer's area).
    Area(BlockPos, BlockPos),
    /// A block that does not fill its cell.
    Shape(BlockPos, Shape),
}

pub struct Overlays {
    outline_pipeline: OutlinePipeline,
    crack_pipeline: CrackPipeline,
    /// What the player aims at.
    pub outline: Option<Outline>,
    /// Blocks being broken, drawn cracked this frame.
    pub cracks: Vec<CrackDraw>,
}

impl Overlays {
    pub(super) fn new(
        device: &wgpu::Device,
        color_format: wgpu::TextureFormat,
        blocks: &BlockPipeline,
    ) -> Self {
        Self {
            outline_pipeline: OutlinePipeline::new(device, color_format, &blocks.camera_layout),
            crack_pipeline: CrackPipeline::new(device, color_format, blocks),
            outline: None,
            cracks: Vec::new(),
        }
    }

    /// Uploads this frame's cracks; call before the render pass begins.
    pub(super) fn prepare(&mut self, gpu: &Gpu) {
        self.crack_pipeline.prepare(gpu, &self.cracks);
    }

    pub(super) fn draw(
        &self,
        gpu: &Gpu,
        pass: &mut wgpu::RenderPass<'_>,
        camera: &Camera,
        blocks: &BlockPipeline,
    ) {
        self.crack_pipeline.draw(pass, blocks);
        if let Some(outline) = self.outline {
            let (low, lines) = outline.lines();
            let corner = DVec3::new(f64::from(low.x), f64::from(low.y), f64::from(low.z));
            self.outline_pipeline
                .draw(&gpu.queue, pass, camera.relative(corner), &lines);
        }
    }

    pub(super) fn clear(&mut self) {
        self.outline = None;
        self.cracks.clear();
    }
}

impl Outline {
    /// The block they start from, and lines in blocks around it.
    fn lines(self) -> (BlockPos, Vec<[Vec3; 2]>) {
        let (low, size, shape) = match self {
            Self::Area(low, high) => {
                let size = [high.x - low.x, high.y - low.y, high.z - low.z];
                (low, size.map(|n| (n + 1) as f32), Shape::Full)
            }
            Self::Shape(pos, shape) => (pos, [1.0; 3], shape),
        };
        let point = |p: [u8; 3]| {
            Vec3::from_array(p.map(|c| f32::from(c) / f32::from(strata_core::shape::UNIT)))
                * Vec3::from_array(size)
        };
        (low, shape.edges().iter().map(|e| e.map(point)).collect())
    }
}
