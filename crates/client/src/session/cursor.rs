//! The mouse cursor: held by the game, or free in the menus.

use super::Session;
use winit::dpi::PhysicalPosition;
use winit::window::CursorGrabMode;

impl Session {
    pub(super) fn set_cursor_captured(&mut self, captured: bool) {
        if self.cursor_captured == captured {
            return;
        }
        let window = &self.surface.window;
        let grab = if captured {
            window
                .set_cursor_grab(CursorGrabMode::Locked)
                .or_else(|_| window.set_cursor_grab(CursorGrabMode::Confined))
        } else {
            // A menu starts from the middle, like the wheel of orders. Where the system does
            // not let the cursor be moved, it stays where it was.
            let (width, height) = self.surface.size();
            let middle = (f64::from(width / 2), f64::from(height / 2));
            if self.input.place_cursor(middle)
                && let Err(error) =
                    window.set_cursor_position(PhysicalPosition::<f64>::from(middle))
            {
                tracing::debug!(%error, "cursor not centred");
            }
            window.set_cursor_grab(CursorGrabMode::None)
        };
        if let Err(error) = grab {
            tracing::warn!(%error, "cursor grab unavailable");
        }
        window.set_cursor_visible(!captured);
        self.cursor_captured = captured;
    }
}
