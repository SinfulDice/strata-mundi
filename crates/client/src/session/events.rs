//! What the window, the keyboard, the mouse and the system keys tell the session.

use super::Session;
use crate::app::ClientError;
use crate::debug_overlay::DebugKeys;
use crate::input::{Action, Binding};
use crate::settings::RENDER_DISTANCE;
use crate::stage::Stage;
use glam::Vec2;
use strata_protocol::ClientMessage;
use winit::event::{DeviceEvent, MouseScrollDelta, WindowEvent};
use winit::keyboard::PhysicalKey;

/// Pixels of trackpad scrolling counted as one wheel notch.
const PIXELS_PER_NOTCH: f64 = 40.0;

impl Session {
    pub fn handle_window_event(&mut self, event: WindowEvent) {
        match event {
            WindowEvent::Resized(size) => self.surface.resize(&self.gpu, size.width, size.height),
            WindowEvent::Focused(focused) => {
                self.focused = focused;
                if !focused {
                    self.input.release_all();
                }
            }
            WindowEvent::KeyboardInput { event, .. } => {
                let pressed = event.state.is_pressed();
                if let (PhysicalKey::Code(code), Some(text), true) =
                    (event.physical_key, &event.text, pressed)
                {
                    self.screens.learn_key(code, text);
                    self.input.add_text(text);
                }
                if let (PhysicalKey::Code(code), false) = (event.physical_key, event.repeat) {
                    self.input.set_binding(Binding::Key(code), pressed);
                }
            }
            WindowEvent::MouseInput { state, button, .. } => {
                self.input
                    .set_binding(Binding::Mouse(button), state.is_pressed());
            }
            WindowEvent::MouseWheel { delta, .. } => self.input.add_scroll(match delta {
                MouseScrollDelta::LineDelta(_, y) => y,
                MouseScrollDelta::PixelDelta(p) => (p.y / PIXELS_PER_NOTCH) as f32,
            }),
            WindowEvent::CursorMoved { position, .. } => {
                self.input.set_cursor((position.x, position.y));
            }
            WindowEvent::Touch(_) => self.input.note_touch(),
            _ => {}
        }
    }

    pub fn handle_device_event(&mut self, event: DeviceEvent) {
        if let DeviceEvent::MouseMotion { delta } = event
            && self.cursor_captured
        {
            self.input
                .add_mouse_motion(Vec2::new(delta.0 as f32, delta.1 as f32));
        }
    }

    pub(super) fn handle_system_actions(&mut self) -> Result<(), ClientError> {
        let keys = DebugKeys {
            pressed: self.input.just_pressed(Action::ToggleDebug),
            held: self.input.is_held(Action::ToggleDebug),
            creatures: self.input.just_pressed(Action::WatchCreatures),
        };
        if self.debug.press(keys)
            && let Stage::Playing(world) = &self.stage
        {
            let watched = world.game.creature_watch.is_some();
            (world.connection).send(ClientMessage::WatchCreatures(!watched));
        }
        if self.input.just_pressed(Action::RenderDistanceDown) {
            self.set_render_distance(self.applied.graphics.render_distance.saturating_sub(1));
        }
        if self.input.just_pressed(Action::RenderDistanceUp) {
            self.set_render_distance(self.applied.graphics.render_distance + 1);
        }
        if self.input.just_pressed(Action::ChangeView) && matches!(self.stage, Stage::Playing(_)) {
            (self.screens).change_settings(|s| s.interface.view = s.interface.view.next());
        }
        if self.input.just_pressed(Action::ReloadResources) {
            self.reload_resources()?;
        }
        Ok(())
    }

    /// Changes how far the world is loaded, while playing.
    pub fn set_render_distance(&mut self, distance: u32) {
        let distance = distance.clamp(RENDER_DISTANCE.0, RENDER_DISTANCE.1);
        tracing::info!(distance, "render distance");
        self.screens.change_settings(|s| {
            s.graphics.render_distance = distance;
            s.preset = None;
        });
    }
}
