//! Boats: putting one down, getting in (`mounts` does the rest), taking it away (creative),
//! and the messages that tell clients about them.

use super::terrain::WorldTerrain;
use super::{Game, MAX_REACH};
use crate::ecs::{Boat, Entity};
use crate::loader::ColumnLoader;
use glam::DVec3;
use strata_core::content::{EntityTypeId, Face};
use strata_core::coords::BlockPos;
use strata_core::physics::{Aabb, BoatBody, Terrain};
use strata_protocol::{EntityState, NetEntity, ServerMessage};

/// More boats than this in a world is surely a mistake (or a hostile client).
const MAX_BOATS: usize = 512;

impl Game {
    /// A new boat of type `kind`; `None` if the type is no boat or there are too many.
    pub fn spawn_boat(&mut self, kind: EntityTypeId, body: BoatBody) -> Option<Entity> {
        self.rules.entity(kind)?.boat?;
        if self.ecs.boats.len() >= MAX_BOATS || !body.position.is_finite() {
            return None;
        }
        let entity = self.ecs.entities.spawn();
        let boat = Boat::new(kind, body);
        self.messages
            .push(ServerMessage::EntitySpawned(state(entity, &boat)));
        self.ecs.boats.insert(entity, boat);
        Some(entity)
    }

    /// Validated use of a boat or dummy item: on the surface of the aimed liquid (boats),
    /// or on the aimed face of a block, where it fits, facing where the player looks.
    pub(super) fn place_entity(
        &mut self,
        loader: &ColumnLoader,
        kind: EntityTypeId,
        against: BlockPos,
        face: Face,
    ) -> Option<Entity> {
        let def = self.rules.entity(kind)?;
        let (size, dummy) = (def.size, def.dummy.is_some());
        let aimed = loader.block(against)?;
        let (cell, height) = match self.rules.liquid(aimed).filter(|_| !dummy) {
            Some(liquid) => (against, liquid.surface),
            None => (self.placement_target(loader, against, face)?, 0.0),
        };
        let centre = DVec3::new(f64::from(cell.x), f64::from(cell.y), f64::from(cell.z));
        let position = centre + DVec3::new(0.5, height, 0.5);
        let body = BoatBody::at(position, self.look()[0]);
        let terrain = self.terrain(loader);
        let fits = !body.aabb(size).collides(&|x, y, z| terrain.shape(x, y, z));
        let allowed = fits && cell.is_valid(self.border) && self.in_reach(cell);
        if !allowed || !self.take_action() {
            return None;
        }
        if dummy {
            // It faces the player.
            return self.spawn_dummy(kind, position, self.look()[0] + std::f32::consts::PI);
        }
        self.spawn_boat(kind, body)
    }

    /// Right click on an entity: gets into a free boat within reach, or tends a
    /// creature.
    pub fn interact_entity(&mut self, loader: &ColumnLoader, id: NetEntity) -> bool {
        let entity = Entity::from_bits(id.0);
        if self.ecs.mobs.get(entity).is_some() {
            return self.tend_mob(loader, entity);
        }
        let free = self
            .ecs
            .boats
            .get(entity)
            .is_some_and(|boat| boat.pilot.is_none());
        let reachable = self.boat_box(entity).is_some_and(|b| self.reaches(&b));
        let walking = !self.is_riding();
        if !(free && reachable && walking) || !self.take_action() {
            return false;
        }
        self.board(entity);
        true
    }

    /// Left click on a boat, creative only: it goes away (its rider gets off).
    pub(super) fn remove_boat(&mut self, loader: &ColumnLoader, entity: Entity) -> bool {
        let reachable = self.boat_box(entity).is_some_and(|b| self.reaches(&b));
        if !(reachable && self.is_creative()) || !self.take_action() {
            return false;
        }
        if let Some(pilot) = self.ecs.boats.get(entity).and_then(|boat| boat.pilot) {
            self.dismount(loader, pilot);
        }
        self.ecs.despawn(entity);
        self.messages
            .push(ServerMessage::EntityRemoved(NetEntity(entity.to_bits())));
        true
    }

    /// Boats to save, and which one the player sits in (index in the list).
    pub fn saved_boats(&self) -> (Vec<(EntityTypeId, BoatBody)>, Option<usize>) {
        let mount = self.ecs.mounts.get(self.player).copied();
        let boats: Vec<_> = self.ecs.boats.iter().collect();
        let seat = boats.iter().position(|(entity, _)| Some(*entity) == mount);
        let list = boats
            .into_iter()
            .map(|(_, boat)| (boat.kind, boat.body))
            .collect();
        (list, seat)
    }

    /// Boats read from a save (`None` for one that could not be read back); the player
    /// gets back into the one they were in.
    pub fn restore_boats(
        &mut self,
        boats: Vec<Option<(EntityTypeId, BoatBody)>>,
        seat: Option<usize>,
    ) {
        let spawned: Vec<Option<Entity>> = boats
            .into_iter()
            .map(|boat| boat.and_then(|(kind, body)| self.spawn_boat(kind, body)))
            .collect();
        if let Some(boat) = seat.and_then(|index| spawned.get(index).copied().flatten()) {
            self.board(boat);
        }
    }

    /// Sends the boats that moved this tick.
    pub(super) fn report_moves(&mut self, moved: &[Entity]) {
        for &entity in moved {
            if let Some(boat) = self.ecs.boats.get(entity) {
                self.messages.push(ServerMessage::EntityMoved {
                    id: NetEntity(entity.to_bits()),
                    position: boat.body.position.to_array(),
                    yaw: boat.body.yaw,
                });
            }
        }
    }

    fn boat_box(&self, entity: Entity) -> Option<Aabb> {
        let boat = self.ecs.boats.get(entity)?;
        Some(boat.body.aabb(self.rules.entity(boat.kind)?.size))
    }

    /// Whether the closest point of `target` is within reach of the eyes.
    pub(super) fn reaches(&self, target: &Aabb) -> bool {
        self.player_body().is_some_and(|body| {
            let eyes = body.eyes();
            eyes.clamp(target.min, target.max).distance(eyes) <= MAX_REACH
        })
    }

    pub(super) fn terrain<'a>(&'a self, loader: &'a ColumnLoader) -> WorldTerrain<'a> {
        WorldTerrain::new(loader, &self.rules, self.border)
    }
}

fn state(entity: Entity, boat: &Boat) -> EntityState {
    let position = boat.body.position.to_array();
    EntityState::new(entity.net(), boat.kind, position, boat.body.yaw)
}

#[cfg(test)]
mod tests;
