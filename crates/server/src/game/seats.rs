//! Chairs: a click sits the player down, their body held there until they jump, sneak,
//! are hurt, or the chair goes. They get up where they stood before.

use super::Game;
use crate::ecs::Seat;
use crate::loader::ColumnLoader;
use glam::DVec3;
use strata_core::content::FormKind;
use strata_core::coords::BlockPos;
use strata_core::physics::{Aabb, Body, EYE_HEIGHT, HEIGHT, WIDTH};
use strata_protocol::ServerMessage;

/// Eyes of a sitting player above the floor.
const SITTING_EYES: f64 = 1.25;
/// Top of the seat above the floor.
const SEAT_TOP: f64 = 9.0 / 16.0;

impl Game {
    pub(super) fn sit_down(&mut self, loader: &ColumnLoader, chair: BlockPos) {
        let taken = (self.ecs.controls.iter())
            .any(|(_, control)| control.seat.is_some_and(|seat| seat.chair == chair));
        let riding = self.ecs.mounts.get(self.player).is_some();
        if taken || riding || !self.is_chair(loader, chair) || !self.take_action() {
            return;
        }
        // From one chair to another, they still get up where they last stood.
        let from = self.seat().map(|seat| seat.from);
        let Some(from) = from.or_else(|| self.player_body().map(|body| body.position)) else {
            return;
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

    fn is_chair(&self, loader: &ColumnLoader, pos: BlockPos) -> bool {
        (loader.block(pos).and_then(|block| self.rules.form(block)))
            .is_some_and(|form| form.kind == FormKind::Chair)
    }

    fn hold_on_seat(&mut self, chair: BlockPos) {
        if let Some(body) = self.ecs.bodies.get_mut(self.player) {
            let feet = SITTING_EYES - EYE_HEIGHT;
            body.position = corner(chair) + DVec3::new(0.5, feet, 0.5);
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
        let gone = loader.block(seat.chair).is_some() && !self.is_chair(loader, seat.chair);
        if seat.leaving || gone {
            let feet = self.standing_place(loader, seat);
            self.leave_seat();
            if let Some(body) = self.ecs.bodies.get_mut(self.player) {
                body.position = feet;
                body.velocity = DVec3::ZERO;
            }
        } else {
            self.hold_on_seat(seat.chair);
        }
    }

    /// Where they stood, if it is still free; on the seat otherwise.
    fn standing_place(&self, loader: &ColumnLoader, seat: Seat) -> DVec3 {
        let terrain = self.terrain(loader);
        let solid = |x, y, z| strata_core::physics::Terrain::shape(&terrain, x, y, z);
        let free = |feet: &DVec3| !Aabb::standing(*feet, WIDTH, HEIGHT).collides(&solid);
        let on_seat = corner(seat.chair) + DVec3::new(0.5, SEAT_TOP, 0.5);
        let on_top = corner(seat.chair) + DVec3::new(0.5, 1.0, 0.5);
        [seat.from, on_seat, on_top]
            .into_iter()
            .find(free)
            .unwrap_or(seat.from)
    }

    /// Hurt while sitting: they get up at the next tick.
    pub(super) fn ask_to_stand(&mut self) {
        if let Some(seat) = (self.ecs.controls.get_mut(self.player)).and_then(|c| c.seat.as_mut()) {
            seat.leaving = true;
        }
    }

    /// Up at once, back where they stood (mode change, teleport, death, boat).
    pub(super) fn leave_seat(&mut self) {
        let seat = (self.ecs.controls.get_mut(self.player)).and_then(|c| c.seat.take());
        let Some(seat) = seat else {
            return;
        };
        if let Some(body) = self.ecs.bodies.get_mut(self.player) {
            body.position = seat.from;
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

fn corner(pos: BlockPos) -> DVec3 {
    DVec3::new(f64::from(pos.x), f64::from(pos.y), f64::from(pos.z))
}
