//! Controls: bindings, sensitivity, gamepad dead zone and movement comforts.

use crate::input::Bindings;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct ControlSettings {
    pub auto_jump: bool,
    /// Climb half-block steps (slabs, from a later version) without jumping.
    pub step_up: bool,
    /// Name of the aimed block at the top of the screen.
    pub show_block_name: bool,
    /// The recharge of the next blow under the crosshair.
    pub attack_indicator: bool,
    /// Under the crosshair, how far the block about to be placed may still reach out.
    pub reach_preview: bool,
    /// Mouse look speed, in percent of the default.
    pub mouse_sensitivity: u32,
    /// Right stick look speed, in percent of the default.
    pub stick_sensitivity: u32,
    pub invert_y: bool,
    /// Stick movements smaller than this are ignored, in percent (drift of worn sticks).
    pub dead_zone: u32,
    pub bindings: Bindings,
}

impl Default for ControlSettings {
    fn default() -> Self {
        Self {
            auto_jump: true,
            step_up: true,
            show_block_name: true,
            attack_indicator: true,
            reach_preview: true,
            mouse_sensitivity: 100,
            stick_sensitivity: 100,
            invert_y: false,
            dead_zone: 15,
            bindings: Bindings::default(),
        }
    }
}

/// Radians per mouse pixel at 100 %.
const MOUSE_RADIANS: f32 = 0.0025;
/// Radians per second at full stick deflection, at 100 %.
const STICK_RADIANS: f32 = 3.0;

/// Bounds of the range settings, shared by the options screen and file checks.
pub const SENSITIVITY: (u32, u32) = (10, 300);
pub const DEAD_ZONE: (u32, u32) = (0, 50);

impl ControlSettings {
    /// Values from a hand-edited file brought back into their ranges.
    pub fn sanitize(&mut self) {
        let clamp = |value: &mut u32, (min, max): (u32, u32)| *value = (*value).clamp(min, max);
        clamp(&mut self.mouse_sensitivity, SENSITIVITY);
        clamp(&mut self.stick_sensitivity, SENSITIVITY);
        clamp(&mut self.dead_zone, DEAD_ZONE);
    }

    pub fn mouse_radians(&self) -> f32 {
        MOUSE_RADIANS * self.mouse_sensitivity as f32 / 100.0
    }

    pub fn stick_radians(&self) -> f32 {
        STICK_RADIANS * self.stick_sensitivity as f32 / 100.0
    }

    pub fn dead_zone_fraction(&self) -> f32 {
        self.dead_zone.min(90) as f32 / 100.0
    }
}
