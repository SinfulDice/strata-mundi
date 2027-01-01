//! Entities other than the local player, as the server last described them, drawn
//! between their last two known poses so they glide at any frame rate. Items on the
//! ground and experience orbs turn and bob; orbs glow and twinkle. Creatures are moved by
//! their `Puppet` and drawn apart (`creatures`).

use crate::creatures::{Outfit, Puppet};
use crate::models::{ModelKind, ModelPose};
use glam::DVec3;
use std::collections::HashMap;
use strata_core::content::{Content, EntityTypeId, ItemId, RigId, SkinId};
use strata_core::physics::TICK;
use strata_protocol::{EntityAction, EntityState, Looks, NetEntity};

mod creatures;
mod ropes;
mod signs;

pub use signs::{Cause, Shown, show_signs};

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
    creature: Option<Creature>,
    /// Under the player, who foresees where it is: the server is not listened to.
    carried: bool,
}

#[derive(Debug, Clone)]
struct Creature {
    /// That of its hide, instead of its model's.
    skin: Option<SkinId>,
    /// In the packs in use.
    rig: RigId,
    puppet: Puppet,
    outfit: Outfit,
    /// Young or grown up, and its coat.
    looks: Looks,
    voice: signs::Voice,
    /// An effect keeps it from being drawn.
    unseen: bool,
    /// Seconds before its effects show again.
    sign_in: f64,
}

impl Creature {
    fn new(id: NetEntity, rig: RigId) -> Self {
        Self {
            skin: None,
            rig,
            puppet: Puppet::new(id),
            outfit: Outfit::default(),
            looks: Looks::default(),
            voice: signs::Voice::new(id),
            unseen: false,
            sign_in: 0.0,
        }
    }
}

impl Creature {
    /// The effects it bears, when it is time to show them again.
    fn bears(&mut self, seconds: f64) -> Option<[Option<u8>; Looks::EFFECTS]> {
        self.sign_in -= seconds;
        if self.sign_in > 0.0 || self.looks.effects.iter().all(Option::is_none) {
            return None;
        }
        self.sign_in = signs::EFFECTS_EVERY;
        Some(self.looks.effects)
    }
}

impl ClientEntity {
    fn is_dying(&self) -> bool {
        (self.creature.as_ref()).is_some_and(|creature| creature.puppet.is_dying())
    }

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
                pitch: 0.0,
            };
        }
        ModelPose {
            position,
            yaw: self.previous.yaw + turn * alpha as f32,
            pitch: self.previous.pitch + (self.current.pitch - self.previous.pitch) * alpha as f32,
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

/// `None` for a place that is not a number: gliding from it would never end.
fn finite_pose(position: [f64; 3], yaw: f32) -> Option<ModelPose> {
    let position = DVec3::from_array(position);
    (position.is_finite() && yaw.is_finite()).then_some(ModelPose {
        position,
        yaw,
        pitch: 0.0,
    })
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
    /// What they did, not shown yet.
    signs: Vec<Shown>,
}

impl ClientEntities {
    /// A new entity; experience orbs (by their type in `content`) float and glow.
    pub fn spawn_from(&mut self, state: EntityState, content: &Content) {
        let kind = content.entities.get(state.kind);
        self.spawn_as(state, kind.is_some_and(|e| e.xp_orb.is_some()));
        if let Some(entity) = self.entities.get_mut(&state.id) {
            let rig = kind.and_then(|e| e.rig);
            entity.creature = rig.map(|rig| Creature::new(state.id, rig));
        }
        self.posed(state.id, state.posture, state.scale);
        self.appears(state.id, state.looks, content);
    }

    fn spawn_as(&mut self, state: EntityState, glows: bool) {
        let Some(pose) = finite_pose(state.position, state.yaw) else {
            return;
        };
        let entity = ClientEntity {
            kind: state.kind,
            item: state.item,
            glows,
            age: 0.0,
            previous: pose,
            current: pose,
            elapsed: 0.0,
            creature: None,
            carried: false,
        };
        self.entities.insert(state.id, entity);
    }

    /// The entity glides from where it is drawn now to the new pose over one tick.
    pub fn moved(&mut self, id: NetEntity, position: [f64; 3], yaw: f32) {
        if let Some(entity) = self.entities.get_mut(&id).filter(|e| !e.carried)
            && let Some(pose) = finite_pose(position, yaw)
        {
            entity.previous = entity.pose();
            let pitch = entity.current.pitch;
            entity.current = ModelPose { pitch, ..pose };
            entity.elapsed = 0.0;
            let jump = entity.previous.position.distance(entity.current.position);
            if jump > TELEPORT {
                entity.previous = entity.current;
            }
        }
    }

    /// Puts the mount of the player where they foresee it, its steps with it.
    pub fn carry(&mut self, id: NetEntity, (feet, yaw): (DVec3, f32), seconds: f64) {
        let Some(entity) = self.entities.get_mut(&id) else {
            return;
        };
        let before = entity.pose();
        let after = ModelPose {
            position: feet,
            yaw,
            pitch: 0.0,
        };
        (entity.previous, entity.current, entity.carried) = (after, after, true);
        if let Some(creature) = &mut entity.creature {
            creature.puppet.follow(before, after, seconds);
        }
    }

    /// Back to where the server says it is.
    pub fn let_go(&mut self, id: NetEntity) {
        if let Some(entity) = self.entities.get_mut(&id) {
            entity.carried = false;
        }
    }

    /// The dying stay until the end of their animation.
    pub fn remove(&mut self, id: NetEntity) {
        if !self.entities.get(&id).is_some_and(ClientEntity::is_dying) {
            self.entities.remove(&id);
        }
    }

    pub fn advance(&mut self, seconds: f64) {
        self.clock += seconds;
        let mut speaking = Vec::new();
        let mut bearing = Vec::new();
        self.entities.retain(|&id, entity| {
            let before = entity.creature.as_ref().map(|_| entity.pose());
            entity.elapsed += seconds;
            entity.age += seconds;
            let after = before.map(|_| entity.pose());
            if let Some(effects) = (entity.creature.as_mut()).and_then(|c| c.bears(seconds)) {
                bearing.extend(effects.into_iter().flatten().map(|effect| (id, effect)));
            }
            match (&mut entity.creature, before, after) {
                (Some(Creature { puppet, voice, .. }), Some(before), Some(after)) => {
                    if voice.speaks(seconds) && !puppet.is_down() {
                        speaking.push(id);
                    }
                    if !entity.carried {
                        puppet.follow(before, after, seconds);
                    }
                    !puppet.is_gone()
                }
                _ => true,
            }
        });
        for id in speaking {
            self.sign(id, EntityAction::Murmur);
        }
        for (id, effect) in bearing {
            self.show(id, |kind| signs::Cause::Bears(kind, effect));
        }
    }

    /// Where the entity is drawn now.
    pub fn pose(&self, id: NetEntity) -> Option<ModelPose> {
        self.entities.get(&id).map(ClientEntity::pose)
    }

    pub fn looks(&self, id: NetEntity) -> Option<Looks> {
        Some(self.entities.get(&id)?.creature.as_ref()?.looks)
    }

    pub fn kind(&self, id: NetEntity) -> Option<EntityTypeId> {
        self.entities.get(&id).map(|entity| entity.kind)
    }

    /// What each entity but the creatures looks like now: its model, pose, and the light it gives itself.
    pub fn models(&self) -> impl Iterator<Item = (ModelKind, ModelPose, Option<u8>)> + '_ {
        self.entities
            .values()
            .filter(|entity| entity.creature.is_none())
            .map(|entity| (entity.model(), entity.pose(), entity.glow()))
    }

    /// Every entity with its type and current pose, but the dying.
    pub fn iter(&self) -> impl Iterator<Item = (NetEntity, EntityTypeId, ModelPose)> + '_ {
        self.entities
            .iter()
            .filter(|(_, entity)| !entity.is_dying())
            .map(|(&id, entity)| (id, entity.kind, entity.pose()))
    }
}

#[cfg(test)]
#[path = "entities/tests.rs"]
mod tests;

#[cfg(test)]
#[allow(clippy::unwrap_used)]
mod look_tests;
