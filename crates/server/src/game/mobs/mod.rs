//! Creatures: entities with a `Mob`, a `Body`, a `Health` and a `MoveIntent`. Each tick
//! they move with the player's physics, push each other aside, suffer from the world, and
//! what changed is told to the client. They sleep in the save with their column
//! (`keeping`).

mod batter;
#[cfg(test)]
mod batter_tests;
mod births;
mod burst;
mod care;
mod cling;
mod crowd;
mod debug;
mod detail;
mod gear;
mod heads;
#[cfg(test)]
mod heads_tests;
mod keeping;
mod leash;
mod life;
mod motion;
mod nature;
#[cfg(test)]
mod nature_tests;
mod pasture;
mod paths;
mod pets;
mod rearing;
mod remains;
#[cfg(test)]
mod remains_tests;
mod reports;
mod strain;
mod sun;
#[cfg(test)]
mod sun_tests;
mod tack;
mod travel;
mod trip;

pub(crate) use batter::Battered;
pub(in crate::game) use births::Meal;
pub use burst::Fuse;
pub use debug::Watch;
pub use detail::Detail;
pub(in crate::game) use gear::known_deed;
pub use leash::Tether;
pub use motion::mob_movement;
pub use pasture::Pasture;
pub use paths::Paths;
pub use tack::Tack;

use super::Game;
use super::minds::ticks;
use crate::ecs::{Entity, Mob, MoveIntent, Thoughts};
use crate::loader::{ColumnLoader, Zone};
use glam::DVec3;
use strata_core::content::EntityTypeId;
use strata_core::coords::{BlockPos, WORLD_HEIGHT};
use strata_core::physics::{Aabb, Body};
use strata_core::survival::Health;
use strata_core::updates::BlockChange;
use strata_protocol::Posture;

/// Creatures awake at once past which no more are made (those of a save always wake).
const MAX_MOBS: usize = 1024;
pub const SCALES: (f32, f32) = (0.1, 8.0);

impl Game {
    /// A new creature of species `kind`, feet at `position`; `None` if the type is no
    /// creature, the place is out of the world or there are too many.
    pub fn spawn_mob(&mut self, kind: EntityTypeId, position: DVec3, yaw: f32) -> Option<Entity> {
        let full = self.ecs.mobs.len() >= MAX_MOBS;
        if full || !self.in_world(position) || !yaw.is_finite() {
            return None;
        }
        self.add_mob(kind, position, yaw)
    }

    fn add_mob(&mut self, kind: EntityTypeId, position: DVec3, yaw: f32) -> Option<Entity> {
        let species = self.rules.entity(kind)?;
        let (def, stature) = (species.mob?, species.stature()?);
        let entity = self.ecs.entities.spawn();
        let rearing = self.born_wild(entity, kind);
        let sated = species.mind.as_ref().map_or(0.0, |mind| mind.sated);
        // A pack that just came is not hungry all at once.
        let sated = self.chance(entity, 15).range((0.0, sated));
        let mob = Mob {
            sated_until: ticks(sated) as u32,
            kind,
            yaw,
            scale: 1.0,
            growing: None,
            age: 0,
            breathless: 0,
            peril: None,
            awake: false,
            fallen: 0.0,
            off_ground: 0,
            posture: Posture::Standing,
            struck: None,
            bitten: None,
            beheading: 0.0,
            data: Default::default(),
            tether: None,
            rider: None,
            tack: Tack::default(),
            helmet: None,
            rearing,
            detail: Detail::Full,
            rest: None,
            fuse: Fuse::default(),
            dormant: false,
            harmless: false,
            sun: None,
            lit_until: 0,
            at_home: false,
            bears: Default::default(),
            followed: None,
            shown: None,
        };
        self.ecs.mobs.insert(entity, mob);
        self.ecs.bodies.insert(entity, Body::of(stature, position));
        self.ecs.healths.insert(entity, Health::full(def.health));
        self.ecs.effects.insert(entity, Default::default());
        self.ecs.intents.insert(entity, MoveIntent::default());
        self.ecs.thoughts.insert(entity, Thoughts::default());
        self.fit_health(entity);
        Some(entity)
    }

    pub fn in_world(&self, position: DVec3) -> bool {
        let border = f64::from(self.border);
        position.is_finite()
            && position.x.abs().max(position.z.abs()) < border
            && (0.0..f64::from(WORLD_HEIGHT)).contains(&position.y)
    }

    /// Its size over that of its species: its box, its eyes and its looks. Growing waits
    /// for enough room (`motion`).
    pub fn resize_mob(&mut self, entity: Entity, scale: f32) {
        let Some(mob) = self.ecs.mobs.get_mut(entity).filter(|_| scale.is_finite()) else {
            return;
        };
        let scale = scale.clamp(SCALES.0, SCALES.1);
        mob.growing = (scale > mob.scale).then_some(scale);
        if mob.growing.is_none() {
            self.set_scale(entity, scale);
        }
    }

    fn set_scale(&mut self, entity: Entity, scale: f32) {
        let (Some(mob), Some(body)) = (
            self.ecs.mobs.get_mut(entity),
            self.ecs.bodies.get_mut(entity),
        ) else {
            return;
        };
        let stature = (self.rules.entity(mob.kind)).and_then(|species| species.stature());
        if let Some(stature) = stature {
            mob.scale = scale;
            mob.rest = None;
            body.stature = stature.scaled(f64::from(mob.scale));
        }
    }

    /// Returns the blocks they changed.
    pub fn mobs_tick(&mut self, loader: &mut ColumnLoader) -> Vec<BlockChange> {
        self.put_mobs_away(loader);
        self.settle_details();
        self.minds_tick(loader);
        self.leash_tick(loader);
        let mut changes = self.travel_tick(loader);
        self.bites_tick(loader, &mut changes);
        self.pasture_tick(loader, &mut changes);
        let terrain = super::terrain::WorldTerrain::new(loader, &self.rules, self.border);
        let loaded = |space: &Aabb| terrain.loaded_around(space);
        let since = std::mem::replace(&mut self.stirred, loader.changes.count());
        let stirred = |space: &Aabb| {
            since != loader.changes.count() && loader.changes.touched(since, &zone_around(space))
        };
        mob_movement(&mut self.ecs, &self.rules, &terrain, (loaded, stirred));
        self.mob_noises();
        self.part_crowds();
        self.mobs_life(loader);
        self.burst_tick(loader, &mut changes);
        self.rearing_tick();
        self.report_mobs(loader);
        self.report_watched();
        changes
    }
}

/// The blocks a body may touch, those it stands on or is pressed against included.
fn zone_around(space: &Aabb) -> Zone {
    let corner = |at: DVec3| {
        let cell = at.floor().as_ivec3();
        BlockPos::new(cell.x, cell.y, cell.z)
    };
    // Walls reach above their block.
    Zone {
        min: corner(space.min - DVec3::new(1.0, 2.0, 1.0)),
        max: corner(space.max + 1.0),
    }
}

#[cfg(test)]
#[allow(clippy::unwrap_used)]
mod bat_tests;
#[cfg(test)]
#[allow(clippy::unwrap_used)]
mod burst_tests;
#[cfg(test)]
#[allow(clippy::unwrap_used)]
mod land_tests;
#[cfg(test)]
#[allow(clippy::unwrap_used)]
mod leash_tests;
#[cfg(test)]
#[allow(clippy::unwrap_used)]
mod pet_tests;
#[cfg(test)]
#[allow(clippy::unwrap_used)]
mod prowler_tests;
#[cfg(test)]
#[allow(clippy::unwrap_used)]
pub(super) mod raise_tests;
#[cfg(test)]
#[allow(clippy::unwrap_used)]
mod spider_tests;
#[cfg(test)]
#[allow(clippy::unwrap_used)]
mod strife_tests;
#[cfg(test)]
#[allow(clippy::unwrap_used)]
mod tack_tests;
#[cfg(test)]
#[allow(clippy::unwrap_used)]
mod tend_tests;
#[cfg(test)]
#[allow(clippy::unwrap_used)]
mod wild_tests;
