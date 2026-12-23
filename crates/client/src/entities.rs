//! Entities other than the local player, as the server last described them, drawn
//! between their last two known poses so they glide at any frame rate. Items on the
//! ground and experience orbs turn and bob; orbs glow and twinkle. Creatures are moved by
//! their `Puppet` and drawn apart (`creatures`).

use crate::creatures::{CreatureFrame, CreatureView, Puppet};
use crate::models::{ModelKind, ModelPose};
use glam::DVec3;
use std::collections::HashMap;
use strata_core::content::{Content, EntityTypeId, ItemId, RigId};
use strata_core::light::PackedLight;
use strata_core::physics::TICK;
use strata_protocol::{EntityAction, EntityState, NetEntity};

/// Turns per second of an item on the ground, and how high it bobs (blocks).
const ITEM_SPIN: f64 = 0.4;
const ITEM_BOB: f64 = 0.06;
/// Twinkles per second of an orb, and its dimmest and brightest light (0 to 15).
const TWINKLE: f64 = 1.5;
const GLOW: (f64, f64) = (10.0, 15.0);

/// Blocks within one tick past which an entity did not walk there: it is drawn at its new
/// place at once.
const TELEPORT: f64 = 8.0;

#[derive(Debug, Clone)]
struct ClientEntity {
    kind: EntityTypeId,
    /// What an item on the ground shows.
    item: Option<ItemId>,
    /// An experience orb: it floats and lights itself.
    glows: bool,
    /// Seconds since it appeared (items turn and bob).
    age: f64,
    previous: ModelPose,
    current: ModelPose,
    /// Seconds since `current` arrived.
    elapsed: f64,
    /// What moves a creature, and its rig in the packs in use.
    puppet: Option<(RigId, Puppet)>,
}

impl ClientEntity {
    fn pose(&self) -> ModelPose {
        let alpha = (self.elapsed / TICK).clamp(0.0, 1.0);
        let turn = shortest_turn(self.previous.yaw, self.current.yaw);
        let position = self.previous.position.lerp(self.current.position, alpha);
        if self.item.is_some() || self.glows {
            let phase = self.age * ITEM_SPIN * std::f64::consts::TAU;
            let bob = (phase.sin() + 1.0) * ITEM_BOB;
            return ModelPose {
                position: position + DVec3::Y * bob,
                yaw: phase as f32,
            };
        }
        ModelPose {
            position,
            yaw: self.previous.yaw + turn * alpha as f32,
        }
    }

    /// The block light an orb gives itself this frame.
    fn glow(&self) -> Option<u8> {
        let wave = (self.age * TWINKLE * std::f64::consts::TAU).sin() * 0.5 + 0.5;
        let (dim, bright) = GLOW;
        self.glows
            .then(|| (dim + (bright - dim) * wave).round() as u8)
    }

    fn model(&self) -> ModelKind {
        self.item
            .map_or(ModelKind::Entity(self.kind), ModelKind::Item)
    }
}

/// From `from` to `to` the short way round, in radians.
pub(crate) fn shortest_turn(from: f32, to: f32) -> f32 {
    use std::f32::consts::{PI, TAU};
    (to - from + PI).rem_euclid(TAU) - PI
}

#[derive(Debug, Clone, Default)]
pub struct ClientEntities {
    entities: HashMap<NetEntity, ClientEntity>,
    /// Seconds played.
    clock: f64,
}

impl ClientEntities {
    /// A new entity; experience orbs (by their type in `content`) float and glow.
    pub fn spawn_from(&mut self, state: EntityState, content: &Content) {
        let kind = content.entities.get(state.kind);
        self.spawn_as(state, kind.is_some_and(|e| e.xp_orb.is_some()));
        if let Some(entity) = self.entities.get_mut(&state.id) {
            let rig = kind.and_then(|e| e.rig);
            entity.puppet = rig.map(|rig| (rig, Puppet::new(state.id)));
        }
    }

    /// Other packs are in use: the creatures take their models of the same species.
    pub fn use_content(&mut self, content: &Content) {
        for (id, entity) in &mut self.entities {
            let rig = content.entities.get(entity.kind).and_then(|e| e.rig);
            entity.puppet = rig.map(|rig| (rig, Puppet::new(*id)));
        }
    }

    fn spawn_as(&mut self, state: EntityState, glows: bool) {
        let pose = ModelPose {
            position: DVec3::from_array(state.position),
            yaw: state.yaw,
        };
        let entity = ClientEntity {
            kind: state.kind,
            item: state.item,
            glows,
            age: 0.0,
            previous: pose,
            current: pose,
            elapsed: 0.0,
            puppet: None,
        };
        self.entities.insert(state.id, entity);
    }

    /// The entity glides from where it is drawn now to the new pose over one tick.
    pub fn moved(&mut self, id: NetEntity, position: [f64; 3], yaw: f32) {
        if let Some(entity) = self.entities.get_mut(&id) {
            entity.previous = entity.pose();
            entity.current = ModelPose {
                position: DVec3::from_array(position),
                yaw,
            };
            entity.elapsed = 0.0;
            let jump = entity.previous.position.distance(entity.current.position);
            if jump > TELEPORT {
                entity.previous = entity.current;
            }
        }
    }

    pub fn looked(&mut self, id: NetEntity, yaw: f32, pitch: f32) {
        if let Some((_, puppet)) = self.puppet(id) {
            puppet.look(yaw, pitch);
        }
    }

    pub fn acted(&mut self, id: NetEntity, action: EntityAction, content: &Content) {
        let yaw = self.pose(id).map_or(0.0, |pose| pose.yaw);
        let rigged = self.puppet(id);
        let rig = rigged.and_then(|(rig, puppet)| Some((content.rigs.get(*rig)?, puppet)));
        match (rig, action) {
            (Some((rig, puppet)), _) => puppet.act(action, rig, yaw),
            (None, EntityAction::Die) => self.remove(id),
            (None, _) => {}
        }
    }

    fn puppet(&mut self, id: NetEntity) -> Option<&mut (RigId, Puppet)> {
        self.entities.get_mut(&id)?.puppet.as_mut()
    }

    /// The dying stay until the end of their animation.
    pub fn remove(&mut self, id: NetEntity) {
        if !self.puppet(id).is_some_and(|(_, p)| p.is_dying()) {
            self.entities.remove(&id);
        }
    }

    pub fn advance(&mut self, seconds: f64) {
        self.clock += seconds;
        self.entities.retain(|_, entity| {
            let before = entity.puppet.as_ref().map(|_| entity.pose());
            entity.elapsed += seconds;
            entity.age += seconds;
            let after = before.map(|_| entity.pose());
            match (&mut entity.puppet, before, after) {
                (Some((_, puppet)), Some(before), Some(after)) => {
                    puppet.follow(before, after, seconds);
                    !puppet.is_gone()
                }
                _ => true,
            }
        });
    }

    /// Fills `frame` with the creatures in view; only their animations move on.
    pub fn show_creatures(
        &mut self,
        view: &CreatureView<'_>,
        light: impl Fn(DVec3) -> PackedLight,
        frame: &mut CreatureFrame,
    ) {
        frame.clear();
        let seen = view.culling();
        for (&id, entity) in &self.entities {
            if let Some((rig_id, puppet)) = &entity.puppet
                && let Some(rig) = view.content.rigs.get(*rig_id)
            {
                let position = entity.pose().position;
                let reach = rig.reach(puppet.is_dying());
                frame.consider(id, seen.distance(position, reach), rig.bones.len());
            }
        }
        frame.keep_nearest();
        let mut next = 0;
        while let Some((id, distance)) = frame.candidate(next) {
            next += 1;
            let Some(entity) = self.entities.get_mut(&id) else {
                continue;
            };
            let pose = entity.pose();
            if let Some((rig_id, puppet)) = &mut entity.puppet
                && let Some(rig) = view.content.rigs.get(*rig_id)
            {
                puppet.refresh(rig, view.quality.refresh(distance), pose.yaw, self.clock);
                let relative = view.camera.relative(pose.position);
                let (flash, light) = (puppet.flash(), light(pose.position));
                frame.add(
                    (*rig_id, rig.skin),
                    puppet.pose(),
                    (relative, pose.yaw),
                    (light, flash),
                );
            }
        }
        frame.batch();
    }

    /// Where the entity is drawn now.
    pub fn pose(&self, id: NetEntity) -> Option<ModelPose> {
        self.entities.get(&id).map(ClientEntity::pose)
    }

    pub fn kind(&self, id: NetEntity) -> Option<EntityTypeId> {
        self.entities.get(&id).map(|entity| entity.kind)
    }

    /// What each entity but the creatures looks like now: its model, pose, and the light it gives itself.
    pub fn models(&self) -> impl Iterator<Item = (ModelKind, ModelPose, Option<u8>)> + '_ {
        self.entities
            .values()
            .filter(|entity| entity.puppet.is_none())
            .map(|entity| (entity.model(), entity.pose(), entity.glow()))
    }

    /// Every entity with its type and current pose, but the dying.
    pub fn iter(&self) -> impl Iterator<Item = (NetEntity, EntityTypeId, ModelPose)> + '_ {
        self.entities
            .iter()
            .filter(|(_, e)| !e.puppet.as_ref().is_some_and(|(_, p)| p.is_dying()))
            .map(|(&id, entity)| (id, entity.kind, entity.pose()))
    }
}

#[cfg(test)]
#[path = "entities/tests.rs"]
mod tests;
