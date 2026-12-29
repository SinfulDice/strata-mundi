//! Riding: getting on and off boats and creatures, and where one gets off. Who rides what
//! is in `Ecs::mounts`; a creature also knows its rider (`Mob::rider`), and how it goes
//! under them. Moving is done by `systems`.

use super::Game;
use super::seat_exit::is_open;
use crate::ecs::{Entity, Rearing, Rider};
use crate::loader::ColumnLoader;
use glam::{DVec2, DVec3};
use strata_core::coords::BlockPos;
use strata_core::physics::{Aabb, BoxSize, Ford, HEIGHT, Handling, Ride, Terrain, WIDTH, depth};
use strata_protocol::commands::Feedback;
use strata_protocol::{MountView, ServerMessage};

/// Space kept between the mount and the player getting off beside it.
const EXIT_GAP: f64 = 0.1;
/// Ticks at full speed that tell how fast it is.
const GALLOPED: u8 = 40;
/// Floors looked for beside it, from its own.
const FLOORS: [f64; 3] = [0.0, 1.0, -1.0];
/// Where the way off is looked at, above both ends.
const MIDDLE: f64 = 1.0;

/// Something to get off of.
struct Perch {
    position: DVec3,
    size: BoxSize,
    forward: DVec2,
    /// Free whatever is around.
    fallback: DVec3,
}

impl Game {
    pub(super) fn is_riding(&self) -> bool {
        self.ecs.mounts.get(self.player).is_some()
    }

    /// Sits the player in `boat` (already checked to be free).
    pub(super) fn board(&mut self, boat: Entity) {
        let player = self.player;
        self.leave_seat();
        let Some(seat) = self.ecs.boats.get_mut(boat) else {
            return;
        };
        seat.pilot = Some(player);
        self.sit_on(boat, None);
    }

    /// Right click on a creature that may be ridden, if it lets them.
    pub(super) fn climb_on(&mut self, loader: &ColumnLoader, entity: Entity) -> bool {
        let Some(mob) = self.ecs.mobs.get(entity) else {
            return false;
        };
        let rideable = self.mount_def_of(entity).is_some() && !mob.rearing.is_young();
        if !rideable || mob.rider.is_some() || self.is_riding() {
            return false;
        }
        let wild = self.may_be_tamed(entity);
        if wild {
            self.notice("mount-wild");
            return false;
        }
        let Some(handling) = self.handling_of(entity) else {
            return false;
        };
        if !self.is_harnessed(entity) {
            self.tell_what_it_lacks(entity);
            return false;
        }
        if !self.has_room(loader, entity, &handling) {
            self.notice("mount-no-room");
            return false;
        }
        self.ride(entity, handling);
        true
    }

    fn tell_what_it_lacks(&mut self, entity: Entity) {
        let needed = self.mount_def_of(entity).and_then(|def| def.needs.as_ref());
        let Some(place) = needed.map(|place| place.translation_key("harness-need")) else {
            return;
        };
        let told = Feedback::ok("mount-bare", &[("place", place)]);
        self.messages.push(ServerMessage::Notice(told));
    }

    pub(super) fn handling_of(&self, entity: Entity) -> Option<Handling> {
        let (mob, body) = (self.ecs.mobs.get(entity)?, self.ecs.bodies.get(entity)?);
        let (def, mount) = (self.rules.mob(mob.kind)?, self.mount_def_of(entity)?);
        let [speed, jump, _] = self.trait_factors(entity);
        let mut handling = Handling::new(mount, def, body.stature);
        handling.speed *= speed;
        handling.jump *= jump;
        Some(handling)
    }

    fn has_room(&self, loader: &ColumnLoader, entity: Entity, handling: &Handling) -> bool {
        let terrain = self.terrain(loader);
        self.ecs.bodies.get(entity).is_some_and(|body| {
            let room = handling.room();
            let both = Aabb::standing(body.position, room.width, room.height);
            !both.collides(&|x, y, z| terrain.shape(x, y, z))
        })
    }

    fn ride(&mut self, entity: Entity, handling: Handling) {
        let player = self.player;
        self.leave_seat();
        self.hold_mind(entity);
        if let Some(mob) = self.ecs.mobs.get_mut(entity) {
            mob.rider = Some(Rider {
                entity: player,
                handling,
                charge: 0,
                gallop: 0,
                leapt: false,
            });
        }
        self.sit_on(entity, Some(handling));
    }

    fn sit_on(&mut self, mount: Entity, handling: Option<Handling>) {
        self.ecs.mounts.insert(self.player, mount);
        if let Some(body) = self.ecs.bodies.get_mut(self.player) {
            body.flying = false;
            body.velocity = DVec3::ZERO;
        }
        let ride = handling.zip(self.ridden());
        self.messages.push(ServerMessage::Mounted(Some(MountView {
            entity: mount.net(),
            ride,
        })));
    }

    /// The creature the player rides, for their client to foresee.
    pub fn ridden(&self) -> Option<Ride> {
        let entity = *self.ecs.mounts.get(self.player)?;
        let mob = self.ecs.mobs.get(entity)?;
        Some(Ride {
            body: *self.ecs.bodies.get(entity)?,
            yaw: mob.yaw,
            charge: mob.rider.as_ref()?.charge,
        })
    }

    /// Unlinks the rider from their mount (or chair). On a creature they are where it
    /// stands, where there is room for them; in a boat, where they were.
    pub(super) fn leave_mount(&mut self, rider: Entity) -> Option<Entity> {
        if rider == self.player {
            self.leave_seat();
        }
        let mount = self.ecs.mounts.remove(rider)?;
        if let Some(boat) = self.ecs.boats.get_mut(mount) {
            boat.pilot = None;
        }
        if let Some(mob) = self.ecs.mobs.get_mut(mount) {
            mob.rider = None;
            let feet = self.ecs.bodies.get(mount).map(|body| body.position);
            if let Some((body, feet)) = self.ecs.bodies.get_mut(rider).zip(feet) {
                body.position = feet;
            }
        }
        self.messages.push(ServerMessage::Mounted(None));
        Some(mount)
    }

    /// The mount is about to go: its rider with it, or not.
    pub(super) fn throw_rider(&mut self, mount: Entity) {
        let rider = (self.ecs.mobs.get(mount)).and_then(|mob| Some(mob.rider.as_ref()?.entity));
        if let Some(rider) = rider {
            self.leave_mount(rider);
        }
    }

    /// Gets off onto firm and harmless ground beside the mount if there is some.
    pub(super) fn dismount(&mut self, loader: &ColumnLoader, rider: Entity) {
        let Some(mount) = self.leave_mount(rider) else {
            return;
        };
        let Some(spot) = (self.perch(mount)).map(|perch| self.exit_spot(loader, &perch)) else {
            return;
        };
        if let Some(body) = self.ecs.bodies.get_mut(rider) {
            body.position = spot;
            body.velocity = DVec3::ZERO;
        }
    }

    fn perch(&self, mount: Entity) -> Option<Perch> {
        if let Some(boat) = self.ecs.boats.get(mount) {
            let size = self.rules.entity(boat.kind)?.size;
            return Some(Perch {
                position: boat.body.position,
                size,
                forward: boat.body.forward(),
                fallback: boat.body.position + DVec3::Y * size.height,
            });
        }
        let (mob, body) = (self.ecs.mobs.get(mount)?, self.ecs.bodies.get(mount)?);
        let (sin, cos) = f64::from(mob.yaw).sin_cos();
        Some(Perch {
            position: body.position,
            size: BoxSize {
                width: body.stature.width,
                height: body.stature.height,
            },
            forward: DVec2::new(sin, -cos),
            fallback: body.position,
        })
    }

    /// Standing ground beside it (at its floor, a block higher or lower), the sides first,
    /// then behind and in front.
    fn exit_spot(&self, loader: &ColumnLoader, perch: &Perch) -> DVec3 {
        let terrain = self.terrain(loader);
        let solid = |x, y, z| terrain.shape(x, y, z);
        let right = DVec2::new(-perch.forward.y, perch.forward.x);
        let reach = perch.size.width / 2.0 + WIDTH / 2.0 + EXIT_GAP;
        let sides = [right, -right, -perch.forward, perch.forward].map(|side| side * reach);
        let ground = perch.position.y.floor();
        let mut beside = sides.into_iter().flat_map(|side| {
            FLOORS.map(|up| {
                let spot = perch.position + DVec3::new(side.x, 0.0, side.y);
                DVec3::new(spot.x, ground + up, spot.z)
            })
        });
        let start = perch.position + DVec3::Y * MIDDLE;
        let found = beside.find(|feet| {
            let body = Aabb::standing(*feet, WIDTH, HEIGHT);
            !body.collides(&solid)
                && body.supported(0.6, &solid)
                && is_open(start, *feet + DVec3::Y * MIDDLE, &solid)
                && self.is_harmless(loader, *feet)
        });
        found.unwrap_or(perch.fallback)
    }

    /// Neither the cell of these feet nor the floor under them hurts.
    fn is_harmless(&self, loader: &ColumnLoader, feet: DVec3) -> bool {
        [0.1, -0.1].into_iter().all(|up| {
            let cell = (feet + DVec3::Y * up).floor().as_ivec3();
            let block = loader.block(BlockPos::new(cell.x, cell.y, cell.z));
            block.is_none_or(|block| self.rules.survival.contact(block).is_none())
        })
    }

    /// What riding teaches of a mount; its screen closes once it is gone or away.
    pub(super) fn mounts_tick(&mut self, loader: &ColumnLoader) {
        let shown = (self.ecs.windows.get(self.player)).and_then(|window| window.mount);
        if shown.is_some_and(|mount| !self.mount_is_open(mount)) {
            self.close_window(loader);
        }
        let mount = self.ecs.mounts.get(self.player).copied();
        let rider = mount.and_then(|mount| Some((mount, self.ecs.mobs.get(mount)?.rider?)));
        let Some((mount, rider)) = rider else {
            return;
        };
        if !self.is_harnessed(mount) {
            self.dismount(loader, self.player);
            return;
        }
        self.find_out(mount, Rearing::HEALTH);
        if rider.gallop >= GALLOPED {
            self.find_out(mount, Rearing::SPEED);
        }
        if rider.leapt {
            self.find_out(mount, Rearing::JUMP);
        }
        self.ford(loader, mount);
    }

    /// Those that do not swim with someone on their back leave them at the deep water.
    fn ford(&mut self, loader: &ColumnLoader, mount: Entity) {
        let Some(ride) = self.ridden() else {
            return;
        };
        let throws = self.mount_def_of(mount).is_some_and(|def| {
            def.water == Ford::Throws && depth(&ride.body, &self.terrain(loader)) > def.seat
        });
        if throws {
            self.dismount(loader, self.player);
        }
    }

    /// Back in the saddle, a save having kept who rode this creature.
    pub(super) fn ride_again(&mut self, entity: Entity) {
        let near = (self.ecs.bodies.get(entity).zip(self.player_body()))
            .is_some_and(|(mount, own)| mount.position.distance(own.position) <= super::MAX_REACH);
        let ready = near && self.is_harnessed(entity);
        let free = ready && !self.is_riding() && !self.is_dead() && self.mode().interacts();
        if let Some(handling) = self.handling_of(entity).filter(|_| free) {
            self.ride(entity, handling);
        }
    }
}
