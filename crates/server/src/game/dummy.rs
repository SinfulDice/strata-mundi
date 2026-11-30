//! Training dummies: put down like boats, they take blows like any living body, fall
//! and slide when pushed, never die and are whole again after a few quiet seconds.
//! Sneaking and hitting one takes it down (its item drops); in creative a blow does.

use super::Game;
use super::drops::column_loaded;
use crate::ecs::{Dummy, Entity};
use crate::loader::ColumnLoader;
use glam::DVec3;
use strata_core::content::{EntityTypeId, ItemAction};
use strata_core::inventory::ItemStack;
use strata_core::physics::{Aabb, ItemBody, step_item};
use strata_core::survival::Health;
use strata_protocol::{EntityState, NetEntity, ServerMessage};

/// More dummies than this in a world is surely a mistake (or a hostile client).
const MAX_DUMMIES: usize = 256;

impl Game {
    /// A new dummy of type `kind` standing at `position`; `None` if the type is no dummy.
    pub fn spawn_dummy(&mut self, kind: EntityTypeId, position: DVec3, yaw: f32) -> Option<Entity> {
        let def = self.rules.entity(kind)?.dummy?;
        if self.ecs.dummies.len() >= MAX_DUMMIES || !position.is_finite() || !yaw.is_finite() {
            return None;
        }
        let entity = self.ecs.entities.spawn();
        let dummy = Dummy {
            kind,
            body: ItemBody::at(position, DVec3::ZERO),
            yaw,
            quiet: 0,
            dealt: 0.0,
            sent: position,
        };
        self.messages
            .push(ServerMessage::EntitySpawned(EntityState {
                id: NetEntity(entity.to_bits()),
                kind,
                position: position.to_array(),
                yaw,
                item: None,
            }));
        self.ecs.dummies.insert(entity, dummy);
        self.ecs.healths.insert(entity, Health::full(def.health));
        Some(entity)
    }

    pub(super) fn dummy_box(&self, entity: Entity) -> Option<Aabb> {
        let dummy = self.ecs.dummies.get(entity)?;
        let size = self.rules.entity(dummy.kind)?.size;
        Some(Aabb::standing(dummy.body.position, size.width, size.height))
    }

    /// Takes the dummy down: its item drops where it stood (none in creative).
    pub(super) fn take_down_dummy(&mut self, entity: Entity) {
        let Some(dummy) = self.ecs.dummies.get(entity) else {
            return;
        };
        let (kind, at) = (dummy.kind, dummy.body.position);
        self.ecs.despawn(entity);
        self.messages
            .push(ServerMessage::EntityRemoved(NetEntity(entity.to_bits())));
        let item = self.rules.item_with(ItemAction::PlaceEntity(kind));
        if let (Some(item), false) = (item, self.is_creative()) {
            self.spill([ItemStack::new(item, 1, &self.rules)], at);
        }
    }

    /// One tick of every dummy: falling and sliding, healing once left alone.
    pub(super) fn dummies_tick(&mut self, loader: &ColumnLoader) {
        let terrain = super::terrain::WorldTerrain {
            loader,
            rules: &self.rules,
            border: self.border,
        };
        let mut moved = Vec::new();
        let mut healed = Vec::new();
        for (entity, dummy) in self.ecs.dummies.iter_mut() {
            dummy.quiet = dummy.quiet.saturating_add(1);
            let Some(def) = self
                .rules
                .entity(dummy.kind)
                .and_then(|e| Some((e.size, e.dummy?)))
            else {
                continue;
            };
            if dummy.quiet == def.1.heal_after {
                dummy.dealt = 0.0;
                healed.push((entity, def.1.health));
            }
            let loaded = column_loaded(&terrain, dummy.body.position);
            if loaded && step_item(&mut dummy.body, def.0.width, &terrain) {
                moved.push(entity);
            }
        }
        for (entity, _) in self.ecs.dummies.iter() {
            if let Some(health) = self.ecs.healths.get_mut(entity) {
                health.tick();
            }
        }
        for (entity, health) in healed {
            self.ecs.healths.insert(entity, Health::full(health));
        }
        for entity in moved {
            self.report_dummy_move(entity);
        }
    }

    fn report_dummy_move(&mut self, entity: Entity) {
        let Some(dummy) = self.ecs.dummies.get_mut(entity) else {
            return;
        };
        if dummy.sent.distance_squared(dummy.body.position) < 1e-6 {
            return;
        }
        dummy.sent = dummy.body.position;
        self.messages.push(ServerMessage::EntityMoved {
            id: NetEntity(entity.to_bits()),
            position: dummy.body.position.to_array(),
            yaw: dummy.yaw,
        });
    }

    /// A blow landed on a dummy: counted, pushed, never deadly.
    pub(super) fn dummy_struck(&mut self, entity: Entity, dealt: f32, push: DVec3) -> f32 {
        if let Some(health) = self.ecs.healths.get_mut(entity) {
            health.current = health.current.max(1.0);
        }
        let Some(dummy) = self.ecs.dummies.get_mut(entity) else {
            return 0.0;
        };
        dummy.quiet = 0;
        dummy.dealt += dealt;
        dummy.body.velocity += push;
        dummy.body.on_ground = false;
        dummy.dealt
    }

    /// The share of knockback a dummy ignores.
    pub(super) fn dummy_resistance(&self, entity: Entity) -> Option<f64> {
        let dummy = self.ecs.dummies.get(entity)?;
        Some(self.rules.entity(dummy.kind)?.dummy?.knockback_resistance)
    }

    /// The dummies to save: type, body, facing.
    pub fn saved_dummies(&self) -> Vec<(EntityTypeId, DVec3, f32)> {
        (self.ecs.dummies.iter())
            .map(|(_, d)| (d.kind, d.body.position, d.yaw))
            .collect()
    }

    pub fn restore_dummies(&mut self, dummies: Vec<(EntityTypeId, DVec3, f32)>) {
        for (kind, position, yaw) in dummies {
            self.spawn_dummy(kind, position, yaw);
        }
    }
}
