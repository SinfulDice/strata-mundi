//! The entities of a scene: placed as the server would tell of them, then moved on for a
//! moment.

use super::Corner;
use crate::world::ClientWorld;
use glam::DVec3;
use serde::Deserialize;
use std::path::Path;
use strata_core::content::{Content, EntityTypeId, ItemId};
use strata_core::coords::BlockPos;
use strata_core::id::Identifier;
use strata_core::pack::PackError;
use strata_core::physics::TICK;
use strata_protocol::{EntityAction, EntityState, LeashEnd, LeashView, Looks, NetEntity, Posture};

#[derive(Debug, Deserialize)]
pub(super) struct SceneEntity {
    kind: Identifier,
    position: (f64, f64, f64),
    #[serde(default)]
    yaw: f32,
    /// What an item lying on the ground shows.
    #[serde(default)]
    item: Option<Identifier>,
    /// A creature arriving at `position`, in blocks per second.
    #[serde(default)]
    speed: f64,
    /// A creature's size over that of its model.
    #[serde(default = "one")]
    scale: f32,
    /// Drawn with the model of its young.
    #[serde(default)]
    young: bool,
    /// It has an owner.
    #[serde(default)]
    tame: bool,
    /// The dye its coat has the colour of; without one, it is shorn.
    #[serde(default)]
    coat: Option<Identifier>,
    /// Its hide, by name.
    #[serde(default)]
    hide: Option<Identifier>,
    /// The items it wears.
    #[serde(default)]
    harness: Vec<Identifier>,
    #[serde(default)]
    helmet: Option<Identifier>,
    /// The effects it bears.
    #[serde(default)]
    effects: Vec<Identifier>,
    /// The post its leash is tied to; `Yours` is in the hand of who looks.
    #[serde(default)]
    leash: Option<(Identifier, SceneEnd)>,
    #[serde(default)]
    posture: Posture,
    /// Where it looks: yaw in the world and pitch, in radians.
    #[serde(default)]
    look: Option<(f32, f32)>,
    /// What it did this many seconds before the capture.
    #[serde(default)]
    action: Option<(EntityAction, f64)>,
}

#[derive(Debug, Clone, Copy, Deserialize)]
enum SceneEnd {
    Yours,
    Post(Corner),
}

fn one() -> f32 {
    1.0
}

impl SceneEntity {
    /// Where it is `ticks` before the capture.
    fn place(&self, ticks: u32) -> DVec3 {
        let (sin, cos) = f64::from(self.yaw).sin_cos();
        let covered = self.speed * f64::from(ticks) * TICK;
        DVec3::from(self.position) - DVec3::new(sin, 0.0, -cos) * covered
    }
}

/// Ticks played by the creatures of a scene before its capture.
const REHEARSAL: u32 = 40;

pub(super) fn populate(
    world: &mut ClientWorld,
    path: &Path,
    content: &Content,
    entities: &[SceneEntity],
) -> Result<(), PackError> {
    let item = |id: &Identifier| {
        let unknown = || PackError::invalid(path, format!("unknown item `{id}`"));
        content.items.key(id).ok_or_else(unknown)
    };
    for (index, entity) in entities.iter().enumerate() {
        let kind = content
            .entities
            .key(&entity.kind)
            .ok_or_else(|| PackError::invalid(path, format!("unknown entity `{}`", entity.kind)))?;
        let (id, place) = (NetEntity(index as u64), entity.place(REHEARSAL));
        let state = EntityState {
            item: entity.item.as_ref().map(item).transpose()?,
            posture: entity.posture,
            scale: entity.scale,
            looks: entity.looks(kind, content, item)?,
            ..EntityState::new(id, kind, place.to_array(), entity.yaw)
        };
        world.entities.spawn_from(state, content);
    }
    let creature = |entity: &SceneEntity| {
        let kind = content.entities.by_identifier(&entity.kind);
        kind.is_some_and(|kind| kind.rig.is_some())
    };
    if entities.iter().any(creature) {
        rehearse(world, content, entities);
    }
    Ok(())
}

impl SceneEntity {
    fn looks(
        &self,
        kind: EntityTypeId,
        content: &Content,
        item: impl Fn(&Identifier) -> Result<ItemId, PackError>,
    ) -> Result<Looks, PackError> {
        let leash = self.leash.as_ref().map(|(leash, end)| {
            let end = match *end {
                SceneEnd::Yours => LeashEnd::Yours,
                SceneEnd::Post((x, y, z)) => LeashEnd::Post(BlockPos::new(x, y, z)),
            };
            item(leash).map(|item| LeashView { item, end })
        });
        Ok(Looks {
            young: self.young,
            tame: self.tame,
            hide: (self.hide.as_ref())
                .and_then(|hide| content.livestock.get(&kind)?.hides.as_ref()?.named(hide)),
            harness: std::array::from_fn(|place| content.items.key(self.harness.get(place)?)),
            helmet: (self.helmet.as_ref()).map(&item).transpose()?,
            coat: (self.coat.as_ref())
                .and_then(|dye| content.livestock.get(&kind)?.coat.as_ref()?.color_of(dye)),
            leash: leash.transpose()?,
            effects: std::array::from_fn(|place| {
                let effect = self.effects.get(place)?;
                let found = content.survival.effects.keys().position(|id| id == effect);
                found.and_then(|index| u8::try_from(index).ok())
            }),
            ..Looks::default()
        })
    }
}

/// Creatures walk to their place, look and act like on the server's messages.
fn rehearse(world: &mut ClientWorld, content: &Content, entities: &[SceneEntity]) {
    for left in (0..REHEARSAL).rev() {
        for (index, entity) in entities.iter().enumerate() {
            let id = NetEntity(index as u64);
            (world.entities).moved(id, entity.place(left).to_array(), entity.yaw);
            if let Some((yaw, pitch)) = entity.look {
                world.entities.looked(id, yaw, pitch);
            }
            if let Some((action, before)) = entity.action
                && (before / TICK).round() as u32 == left + 1
            {
                world.entities.acted(id, action, content);
            }
        }
        world.entities.advance(TICK);
    }
}
