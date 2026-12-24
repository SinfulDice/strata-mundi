//! Chairs: a click sits the player down, their body held there until they jump, sneak,
//! are hurt, or the chair goes. Where they get up: `seat_exit`.

use super::Game;
use super::seat_exit::seat as above_chair;
use crate::ecs::Seat;
use crate::loader::ColumnLoader;
use glam::DVec3;
use strata_core::coords::BlockPos;
use strata_core::physics::Body;
use strata_protocol::ServerMessage;

impl Game {
    pub(super) fn sit_down(&mut self, loader: &ColumnLoader, chair: BlockPos) {
        let taken = (self.ecs.controls.iter())
            .any(|(_, control)| control.seat.is_some_and(|seat| seat.chair == chair));
        let riding = self.ecs.mounts.get(self.player).is_some();
        if taken || riding || !self.is_chair(loader, chair) || !self.take_action() {
            return;
        }
        let Some(position) = self.player_body().map(|body| body.position) else {
            return;
        };
        if !self.has_head_room(loader, chair) {
            self.notice("chair-no-room");
            return;
        }
        // From one chair to another, they get up where they last stood only if they could
        // go straight there.
        let from = match self.seat() {
            Some(seat) if self.reaches_from_seat(loader, chair, seat.from) => seat.from,
            Some(_) => self.beside_chair(loader, chair),
            None => {
                self.land_on(chair);
                position
            }
        };
        if let Some(control) = self.ecs.controls.get_mut(self.player) {
            control.seat = Some(Seat {
                chair,
                from,
                leaving: false,
            });
        }
        self.hold_on_seat(chair);
        self.messages.push(ServerMessage::Seated(Some(chair)));
        self.progress(strata_core::advancement::Event::Furnished(
            strata_core::advancement::Furnishing::Sit,
        ));
    }

    fn seat(&self) -> Option<Seat> {
        self.ecs.controls.get(self.player)?.seat
    }

    /// Falling onto a chair is still a fall.
    fn land_on(&mut self, chair: BlockPos) {
        let fallen = (self.ecs.healths.get_mut(self.player)).map_or(0.0, |health| {
            health.follow_fall(f64::from(chair.y), 0.0, true, false)
        });
        if let Some(control) = self.ecs.controls.get_mut(self.player) {
            control.fallen = control.fallen.max(fallen);
        }
    }

    fn hold_on_seat(&mut self, chair: BlockPos) {
        if let Some(body) = self.ecs.bodies.get_mut(self.player) {
            // The model sits so that its eyes are as high as when it stands on the floor.
            body.position = above_chair(chair, 0.0);
            body.velocity = DVec3::ZERO;
            body.flying = false;
            body.on_ground = true;
        }
        if let Some(health) = self.ecs.healths.get_mut(self.player) {
            health.fall_peak = None;
        }
    }

    /// Keeps the sitting player in place, or lets them up when they ask or the chair is
    /// gone.
    pub(super) fn seats_tick(&mut self, loader: &ColumnLoader) {
        let Some(seat) = self.seat() else {
            return;
        };
        // Kept true at every tick: a save, a death or a boat may take them up any time.
        let feet = match self.holds_standing(loader, seat.from) {
            true => seat.from,
            false => self.beside_chair(loader, seat.chair),
        };
        if let Some(seat) = (self.ecs.controls.get_mut(self.player)).and_then(|c| c.seat.as_mut()) {
            seat.from = feet;
        }
        let gone = loader.block(seat.chair).is_some() && !self.is_chair(loader, seat.chair);
        if seat.leaving || gone {
            self.leave_seat();
        } else {
            self.hold_on_seat(seat.chair);
        }
    }

    /// Hurt while sitting: they get up at the next tick.
    pub(super) fn ask_to_stand(&mut self) {
        if let Some(seat) = (self.ecs.controls.get_mut(self.player)).and_then(|c| c.seat.as_mut()) {
            seat.leaving = true;
        }
    }

    /// Up at once, at the place kept by `seats_tick` (also: mode change, teleport, death,
    /// boat).
    pub(super) fn leave_seat(&mut self) {
        let seat = (self.ecs.controls.get_mut(self.player)).and_then(|c| c.seat.take());
        let Some(seat) = seat else {
            return;
        };
        if let Some(body) = self.ecs.bodies.get_mut(self.player) {
            body.position = seat.from;
            body.velocity = DVec3::ZERO;
        }
        self.messages.push(ServerMessage::Seated(None));
    }

    /// The body a save keeps: a sitting player comes back standing beside the chair.
    pub fn saved_body(&self) -> Option<Body> {
        let body = *self.player_body()?;
        Some(match self.seat() {
            Some(seat) => Body {
                position: seat.from,
                ..body
            },
            None => body,
        })
    }
}
