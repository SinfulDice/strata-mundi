//! What the shaders know of the frame, for the world and for the arms before the eyes.

use super::Renderer;
use super::block_pipeline::CameraUniform;
use super::options::{FOG_START, IMMERSED_FOG_LEAD, MIN_AMBIENT, linear_rgb};
use crate::camera::hand_projection;
use crate::creatures::Layer;
use glam::DVec3;

/// Depth from which only the arms are drawn (1 at the near plane).
const HAND_DEPTH: f32 = 0.96;
/// About where the hand is from the eyes.
const HAND_PLACE: [f32; 3] = [0.4, -0.3, -0.7];

impl Renderer {
    /// Fog over the horizontal distance into the sky, or a thick full-distance fog of the
    /// liquid's color with the eyes inside one.
    pub(super) fn camera_uniform(&self, view_proj: [[f32; 4]; 4], eyes: DVec3) -> CameraUniform {
        let (fog, color, full) = match self.immersion {
            Some(liquid) => {
                let end = liquid.distance.max(0.5);
                let color = linear_rgb(liquid.color);
                ([-end * IMMERSED_FOG_LEAD, end, 1.0], color, 1.0)
            }
            None => (
                [
                    self.options.fog_end * FOG_START,
                    self.options.fog_end,
                    f32::from(u8::from(self.options.fog)),
                ],
                self.sky.fog,
                0.0,
            ),
        };
        CameraUniform {
            view_proj,
            options: [self.ambient_occlusion, fog[0], fog[1], fog[2]],
            sky: color.extend(1.0).to_array(),
            effects: [
                self.time,
                f32::from(u8::from(self.options.animated_textures)),
                full,
                f32::from(u8::from(self.options.texture_variants)),
            ],
            light: [
                self.sky.light.clamp(0.0, 1.0),
                self.options.brightness,
                MIN_AMBIENT,
                0.0,
            ],
            held: self.held_uniform(eyes),
        }
    }

    /// The held light relative to the camera of this frame.
    fn held_uniform(&self, eyes: DVec3) -> [f32; 4] {
        let (place, level) = self.held_light;
        let relative = (place - eyes).as_vec3();
        [relative.x, relative.y, relative.z, level]
    }

    /// The camera of what is before the eyes: its own field of view, no fog.
    pub(super) fn hand_uniform(&self, world: CameraUniform, aspect: f32) -> CameraUniform {
        let [ambient_occlusion, start, end, _] = world.options;
        let [x, y, z] = HAND_PLACE;
        CameraUniform {
            view_proj: hand_projection(aspect).to_cols_array_2d(),
            options: [ambient_occlusion, start, end, 0.0],
            held: [x, y, z, self.hand_light],
            ..world
        }
    }

    /// In the nearest slice of depth: nothing of the world comes before the arms, and they
    /// hide each other.
    pub(super) fn draw_hands(&self, pass: &mut wgpu::RenderPass<'_>, size: (u32, u32)) {
        pass.set_viewport(0.0, 0.0, size.0 as f32, size.1 as f32, HAND_DEPTH, 1.0);
        self.creatures.draw(pass, &self.blocks, Layer::View);
        self.models.draw_in_hand(pass, &self.blocks);
    }
}
