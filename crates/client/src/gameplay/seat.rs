//! Sitting on a chair, in a boat, on a creature.

use super::Gameplay;
use crate::seats::chair_seat;
use strata_protocol::MountView;

impl Gameplay {
    /// In a boat or on a chair, the server alone moves the player; a creature they ride is
    /// foreseen.
    pub(super) fn follow_seat(&mut self) {
        let held = self.is_riding() || self.seat.is_some();
        if let Some(player) = &mut self.player {
            player.riding = held && !player.is_mounted();
        }
    }

    /// Whether what they ride has a screen of its own.
    pub fn rides_harnessed(&self) -> bool {
        let kind = (self.interaction.mount).and_then(|id| self.view.world.entities.kind(id));
        let species = kind.and_then(|kind| self.info.content.entities.get(kind));
        let mount = species.and_then(|species| species.mount.as_ref());
        self.mode.interacts() && mount.is_some_and(|mount| !mount.places.is_empty())
    }

    /// How charged the jump of their mount is, while it is held.
    pub fn jump_charge(&self) -> Option<f32> {
        self.player.as_ref()?.jump_charge()
    }

    pub(super) fn get_on(&mut self, mount: Option<MountView>) {
        if let Some(before) = self.interaction.mount.take() {
            self.view.world.entities.let_go(before);
        }
        self.interaction.mount = mount.map(|mount| mount.entity);
        if let Some(player) = &mut self.player {
            player.ride(mount.and_then(|mount| mount.ride));
        }
    }

    /// The creature under the player is drawn where it is foreseen.
    pub(super) fn carry_mount(&mut self, dt: f32) {
        let place = self.player.as_ref().and_then(|player| player.mount_place());
        if let Some((mount, (feet, yaw))) = self.interaction.mount.zip(place) {
            (self.view.world.entities).carry(mount, (feet, yaw), f64::from(dt));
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
