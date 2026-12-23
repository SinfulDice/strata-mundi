//! Sitting on a chair.

use super::Gameplay;
use crate::seats::chair_seat;

impl Gameplay {
    /// In a boat or on a chair, the server alone moves the player.
    pub(super) fn follow_seat(&mut self) {
        let held = self.is_riding() || self.seat.is_some();
        if let Some(player) = &mut self.player {
            player.riding = held;
        }
    }

    /// Just seated, the player looks where the chair does; they may then look around.
    pub(super) fn face_chair_front(&mut self) {
        let seat = (self.seat).and_then(|at| chair_seat(&self.info.content, &self.view.world, at));
        if let Some((_, yaw)) = seat {
            self.camera.yaw = yaw;
        }
    }
}
