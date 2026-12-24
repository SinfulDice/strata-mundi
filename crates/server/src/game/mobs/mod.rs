//! Creatures: entities with a `Mob`, a `Body`, a `Health` and a `MoveIntent`. Each tick
//! they move with the player's physics, push each other aside, suffer from the world, and
//! what changed is told to the client. They sleep in the save with their column
//! (`keeping`).

mod crowd;
mod keeping;
mod life;
mod motion;
mod reports;

pub use motion::mob_movement;

use super::Game;
use crate::ecs::{Entity, Mob, MoveIntent};
use crate::loader::ColumnLoader;
use glam::DVec3;
use strata_core::content::EntityTypeId;
use strata_core::coords::WORLD_HEIGHT;
use strata_core::physics::{Aabb, Body};
use strata_core::survival::Health;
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
        let mob = Mob {
            kind,
            yaw,
            scale: 1.0,
            growing: None,
            age: 0,
            breathless: 0,
            awake: false,
            fallen: 0.0,
            off_ground: 0,
            posture: Posture::Standing,
            struck: None,
            data: Default::default(),
            shown: None,
        };
        self.ecs.mobs.insert(entity, mob);
        self.ecs.bodies.insert(entity, Body::of(stature, position));
        self.ecs.healths.insert(entity, Health::full(def.health));
        self.ecs.effects.insert(entity, Default::default());
        self.ecs.intents.insert(entity, MoveIntent::default());
        Some(entity)
    }

    fn in_world(&self, position: DVec3) -> bool {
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
            body.stature = stature.scaled(f64::from(mob.scale));
        }
    }

    pub fn mobs_tick(&mut self, loader: &mut ColumnLoader) {
        self.put_mobs_away(loader);
        let terrain = super::terrain::WorldTerrain {
            loader,
            rules: &self.rules,
            border: self.border,
        };
        let loaded = |space: &Aabb| terrain.loaded_around(space);
        mob_movement(&mut self.ecs, &self.rules, &terrain, loaded);
        self.part_crowds();
        self.mobs_life(loader);
        self.report_mobs(loader);
    }
}
