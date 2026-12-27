//! What is drawn over the world's blocks: the outline of the aimed block and the cracks
//! of the blocks being broken, and the lines of the debug view of creatures.

mod cracks;
mod lines;

pub use cracks::{CrackDraw, MAX_CRACKS};
pub use lines::LineEnd;

use super::Gpu;
use super::block_pipeline::BlockPipeline;
use crate::camera::Camera;
use cracks::CrackPipeline;
use glam::{DVec3, Vec3};
use lines::LinePipeline;
use strata_core::coords::BlockPos;
use strata_core::shape::Shape;

/// Slightly larger than the block so the lines are not hidden by its faces.
const GROW: f32 = 0.002;
const OUTLINE: [u8; 4] = [0, 0, 0, 140];
/// Lines at most: more than any shape has, and for the debug view.
const OUTLINE_LINES: usize = 128;
const DEBUG_LINES: usize = 2048;

/// What the outline goes around.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Outline {
    /// Whole blocks, from the lowest to the highest (a hammer's area).
    Area(BlockPos, BlockPos),
    /// A block that does not fill its cell.
    Shape(BlockPos, Shape),
}

pub struct Overlays {
    outline_pipeline: LinePipeline,
    debug_pipeline: LinePipeline,
    crack_pipeline: CrackPipeline,
    /// What the player aims at.
    pub outline: Option<Outline>,
    /// Blocks being broken, drawn cracked this frame.
    pub cracks: Vec<CrackDraw>,
    /// Seen through everything, two ends each; drawn once.
    pub debug: Vec<LineEnd>,
}

impl Overlays {
    pub(super) fn new(
        device: &wgpu::Device,
        color_format: wgpu::TextureFormat,
        blocks: &BlockPipeline,
    ) -> Self {
        let lines = |hidden, most| {
            LinePipeline::new(device, color_format, &blocks.camera_layout, (hidden, most))
        };
        Self {
            outline_pipeline: lines(wgpu::CompareFunction::GreaterEqual, OUTLINE_LINES),
            debug_pipeline: lines(wgpu::CompareFunction::Always, DEBUG_LINES),
            crack_pipeline: CrackPipeline::new(device, color_format, blocks),
            outline: None,
            cracks: Vec::new(),
            debug: Vec::new(),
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
            let corner = camera.relative(corner);
            let grown = |p: Vec3| corner + p + (p - Vec3::splat(0.5)).signum() * GROW;
            let ends: Vec<LineEnd> = (lines.iter().flatten())
                .map(|&p| LineEnd::new(grown(p), OUTLINE))
                .collect();
            self.outline_pipeline.draw(&gpu.queue, pass, &ends);
        }
        self.debug_pipeline.draw(&gpu.queue, pass, &self.debug);
    }

    pub(super) fn clear(&mut self) {
        self.outline = None;
        self.cracks.clear();
        self.debug.clear();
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
