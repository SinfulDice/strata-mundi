//! The creature a player rides, taken out of the storages while their inputs move it.

use crate::ecs::{Entity, Mob, Storage};
use strata_core::physics::{Body, Handling, MoveInput, Ride, Terrain, depth, step_ride};
use strata_core::survival::Health;

pub(super) struct Steed {
    entity: Entity,
    ride: Ride,
    handling: Handling,
    fallen: f64,
}

impl Steed {
    pub(super) fn of(
        mount: Option<Entity>,
        mobs: &Storage<Mob>,
        bodies: &Storage<Body>,
    ) -> Option<Self> {
        let entity = mount?;
        let mob = mobs.get(entity)?;
        let borne = mob.rider.as_ref()?;
        Some(Self {
            entity,
            ride: Ride {
                body: *bodies.get(entity)?,
                yaw: mob.yaw,
                charge: borne.charge,
            },
            handling: borne.handling,
            fallen: 0.0,
        })
    }

    pub(super) fn step(
        &mut self,
        healths: &mut Storage<Health>,
        input: &MoveInput,
        terrain: &impl Terrain,
    ) {
        step_ride(&mut self.ride, input, &self.handling, terrain);
        let body = &self.ride.body;
        let cushioned = depth(body, terrain) > 0.0;
        if let Some(health) = healths.get_mut(self.entity) {
            let (height, speed) = (body.position.y, body.velocity.y);
            let fallen = health.follow_fall(height, speed, body.on_ground, cushioned);
            self.fallen = self.fallen.max(fallen);
        }
    }

    /// Back in the storages, its rider on it.
    pub(super) fn settle(self, rider: Entity, mobs: &mut Storage<Mob>, bodies: &mut Storage<Body>) {
        let Ride { body, yaw, charge } = self.ride;
        if let Some(mob) = mobs.get_mut(self.entity) {
            mob.yaw = yaw;
            mob.fallen = mob.fallen.max(self.fallen);
            if let Some(borne) = &mut mob.rider {
                borne.charge = charge;
            }
        }
        if let Some(own) = bodies.get_mut(self.entity) {
            let stature = own.stature;
            *own = Body { stature, ..body };
        }
        if let Some(own) = bodies.get_mut(rider) {
            own.position = self.ride.seat(&self.handling);
            own.velocity = body.velocity;
            (own.on_ground, own.flying) = (false, false);
        }
    }
}
