//! Entity types (`entities/<name>.ron`).

use super::block::Block;
use super::block_load::Presented;
pub use super::entity_model::ModelBox;
use super::entity_model::load_models;
use super::mob::MobDef;
use super::projectile::ProjectileDef;
use super::registry::{BlockId, EntityTypeId, Registry, RigId, TextureId};
use super::sign::{EntityAction, SignDef, Signs, resolve_signs};
use crate::id::Identifier;
use crate::mind::{Kinds, Mind, check_names, load_minds, mind_of};
use crate::pack::{PackError, PackSet, Sourced};
use crate::physics::{BoatHandling, BoxSize, MountDef, Stature};
use crate::rig::Rig;
use serde::Deserialize;
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::sync::Arc;

/// An entity type as written in the pack.
#[derive(Debug, Clone, Deserialize)]
#[serde(rename = "Entity", deny_unknown_fields)]
pub struct EntityDef {
    /// Boxes painted all over with `texture`; or else an articulated `rig`.
    #[serde(default)]
    pub model: Option<Identifier>,
    /// Texture painted on every face of the model (repeated every block).
    #[serde(default)]
    pub texture: Option<Identifier>,
    /// Articulated model (`rigs/`), which has its own skin and moves.
    #[serde(default)]
    pub rig: Option<Identifier>,
    /// Collision box: square footprint width and height, in blocks.
    pub size: (f64, f64),
    /// Makes it a boat with this handling.
    #[serde(default)]
    pub boat: Option<BoatHandling>,
    /// Makes it the entity of items lying on the ground.
    #[serde(default)]
    pub dropped_item: Option<DroppedItemDef>,
    /// Makes it the entity of experience orbs.
    #[serde(default)]
    pub xp_orb: Option<XpOrbDef>,
    /// Makes it a training dummy.
    #[serde(default)]
    pub dummy: Option<DummyDef>,
    /// Makes it a living creature.
    #[serde(default)]
    pub mob: Option<MobDef>,
    /// A creature that may be ridden.
    #[serde(default)]
    pub mount: Option<MountDef>,
    /// How the creature decides (`minds/`); without one it stays where it is.
    #[serde(default)]
    pub mind: Option<Identifier>,
    /// Makes it something thrown.
    #[serde(default)]
    pub projectile: Option<ProjectileDef>,
    /// What it leaves when it dies (`loot_tables/`).
    #[serde(default)]
    pub loot: Option<Identifier>,
    #[serde(default)]
    pub signs: BTreeMap<EntityAction, SignDef>,
}

/// A training dummy: put down like a boat, it takes hits, tells the damage dealt and
/// never dies. Sneaking and hitting it takes it down.
#[derive(Debug, Clone, Copy, PartialEq, Deserialize)]
#[serde(rename = "Dummy", deny_unknown_fields)]
pub struct DummyDef {
    /// The health the hits are counted against; it never goes below 1.
    pub health: f32,
    /// Ticks without a hit before it is whole again and its count starts over.
    pub heal_after: u32,
    /// Share of the knockback it ignores, 0 to 1.
    #[serde(default)]
    pub knockback_resistance: f64,
}

/// How experience orbs behave: they fall, fly to a player nearby, join each other.
#[derive(Debug, Clone, Copy, PartialEq, Deserialize)]
#[serde(rename = "XpOrb", deny_unknown_fields)]
pub struct XpOrbDef {
    /// Seconds before an orb disappears; 0 = never.
    pub lifetime: u32,
    /// Distance from the player's eyes within which orbs fly to them, in blocks.
    pub attract_radius: f64,
    /// Speed added each tick towards the player, at the closest (blocks per tick).
    pub attract_speed: f64,
    /// Distance from the player's body within which orbs are taken, in blocks.
    pub pickup_radius: f64,
    /// Orbs closer than this join, in blocks.
    pub merge_radius: f64,
    /// Ticks between two passes joining nearby orbs.
    pub merge_period: u32,
    /// Most orbs in a dimension; past it, the new orb joins the nearest one.
    pub max_count: u32,
}
/// How items lying on the ground behave.
#[derive(Debug, Clone, Copy, PartialEq, Deserialize)]
#[serde(rename = "DroppedItem", deny_unknown_fields)]
pub struct DroppedItemDef {
    /// Seconds before an item left on the ground disappears; 0 = never.
    #[serde(default = "five_minutes")]
    pub lifetime: u32,
    /// Ticks before a thrown item can be picked up again.
    #[serde(default = "pickup_delay")]
    pub pickup_delay: u32,
    /// Distance from the player's feet within which items are picked up, in blocks.
    #[serde(default = "pickup_radius")]
    pub pickup_radius: f64,
    /// Equal stacks closer than this join, in blocks.
    #[serde(default = "merge_radius")]
    pub merge_radius: f64,
    /// Ticks between two passes joining nearby stacks.
    #[serde(default = "merge_period")]
    pub merge_period: u32,
    /// Most items on the ground in a dimension; past it, the oldest go first.
    #[serde(default = "max_count")]
    pub max_count: u32,
}

fn merge_period() -> u32 {
    10
}

fn max_count() -> u32 {
    1024
}

fn five_minutes() -> u32 {
    300
}

fn pickup_delay() -> u32 {
    40
}

fn pickup_radius() -> f64 {
    1.5
}

fn merge_radius() -> f64 {
    0.75
}

/// A loaded entity type.
#[derive(Debug, Clone, PartialEq)]
pub struct EntityType {
    pub boxes: Vec<ModelBox>,
    pub texture: TextureId,
    /// Drawn instead of the boxes.
    pub rig: Option<RigId>,
    pub size: BoxSize,
    pub boat: Option<BoatHandling>,
    pub dropped_item: Option<DroppedItemDef>,
    pub xp_orb: Option<XpOrbDef>,
    pub dummy: Option<DummyDef>,
    pub mob: Option<MobDef>,
    pub mount: Option<MountDef>,
    pub mind: Option<Arc<Mind>>,
    pub projectile: Option<ProjectileDef>,
    pub loot: Option<Identifier>,
    pub signs: Signs,
}

impl EntityType {
    /// The body of a creature of this type at its full size.
    pub fn stature(&self) -> Option<Stature> {
        let size = (self.size.width, self.size.height);
        self.mob.map(|mob| mob.stature(size))
    }
}

pub(super) fn load_entities(
    packs: &PackSet,
    presented: &Presented<'_>,
    (rigs, blocks): (&Registry<RigId, Rig>, &Registry<BlockId, Block>),
    loots: &mut Vec<(Identifier, PathBuf)>,
    errors: &mut Vec<PackError>,
) -> Registry<EntityTypeId, EntityType> {
    let models = load_models(packs, errors);
    let (mut entities, mut minded) = (Registry::default(), Vec::new());
    for (id, Sourced { value, source }) in packs.layered::<EntityDef>("entities", errors) {
        let mind = value.mind.clone();
        loots.extend((value.loot.clone()).map(|loot| (loot, source.clone())));
        if mind.is_some() && value.mob.is_none() {
            errors.push(PackError::invalid(&source, "only a `mob` has a `mind`"));
        }
        let Some(entity) = entity_type(value, &models, (presented, rigs), &source, errors) else {
            continue;
        };
        match entities.insert(id, entity) {
            Some(kind) => minded.extend(mind.map(|mind| (kind, mind, source))),
            None => errors.push(PackError::invalid(&source, "too many entity types")),
        }
    }
    give_minds((&mut entities, blocks), &minded, packs, errors);
    entities
}

/// Once every species is known: minds are about others.
fn give_minds(
    (entities, blocks): (
        &mut Registry<EntityTypeId, EntityType>,
        &Registry<BlockId, Block>,
    ),
    minded: &[(EntityTypeId, Identifier, PathBuf)],
    packs: &PackSet,
    errors: &mut Vec<PackError>,
) {
    let minds = load_minds(packs, errors);
    for (_, mind, source) in minded {
        if !minds.contains_key(mind) {
            errors.push(PackError::invalid(source, format!("unknown mind `{mind}`")));
        }
    }
    let kinds = Kinds {
        blocks,
        species: (entities.iter())
            .filter(|(_, _, entity)| entity.mob.is_some())
            .map(|(kind, id, _)| (id, kind))
            .collect(),
        minds: minded.iter().map(|(kind, mind, _)| (*kind, mind)).collect(),
        projectiles: (entities.iter())
            .filter(|(_, _, entity)| entity.projectile.is_some())
            .map(|(_, id, _)| id)
            .collect(),
    };
    check_names(&minds, &kinds, errors);
    let ready: BTreeMap<_, _> = (minded.iter())
        .map(|(kind, mind, _)| (*kind, mind_of(*kind, mind, &minds, &kinds)))
        .collect();
    for (kind, _, entity) in entities.iter_mut() {
        entity.mind = ready.get(&kind).cloned().flatten();
    }
}

fn entity_type(
    def: EntityDef,
    models: &BTreeMap<Identifier, Vec<ModelBox>>,
    (presented, rigs): (&Presented<'_>, &Registry<RigId, Rig>),
    source: &Path,
    errors: &mut Vec<PackError>,
) -> Option<EntityType> {
    let (width, height) = def.size;
    let sized = |v: f64| v.is_finite() && (0.1..=4.0).contains(&v);
    if !sized(width) || !sized(height) {
        errors.push(PackError::invalid(
            source,
            "size must be between 0.1 and 4 blocks",
        ));
        return None;
    }
    let look = match (&def.rig, &def.model, &def.texture) {
        (Some(rig), None, None) => rigged(rig, rigs, def.size, source, errors),
        (None, Some(model), Some(texture)) => {
            let Some(boxes) = models.get(model) else {
                let message = format!("unknown model `{model}`");
                errors.push(PackError::invalid(source, message));
                return None;
            };
            let layer = presented.textures.layer(texture);
            if layer.is_none() {
                let message = format!("unknown texture `{texture}`");
                errors.push(PackError::invalid(source, message));
            }
            Look {
                boxes: boxes.clone(),
                texture: layer.unwrap_or(TextureId::MISSING),
                rig: None,
            }
        }
        _ => {
            let message = "an entity has either a `rig`, or a `model` and its `texture`";
            errors.push(PackError::invalid(source, message));
            return None;
        }
    };
    let mount = def.mount.filter(|mount| {
        let mistake = match def.mob {
            Some(_) => mount.mistake(),
            None => Some("only a `mob` is ridden"),
        };
        if let Some(mistake) = mistake {
            errors.push(PackError::invalid(source, format!("mount: {mistake}")));
        }
        mistake.is_none()
    });
    Some(EntityType {
        mount,
        boxes: look.boxes,
        texture: look.texture,
        rig: look.rig,
        size: BoxSize { width, height },
        boat: def
            .boat
            .filter(|handling| valid_handling(handling, source, errors)),
        dropped_item: def.dropped_item.filter(|item| {
            let valid = [item.pickup_radius, item.merge_radius]
                .iter()
                .all(|r| r.is_finite() && (0.0..=8.0).contains(r));
            if !valid {
                errors.push(PackError::invalid(
                    source,
                    "dropped item: radii between 0 and 8",
                ));
            }
            valid
        }),
        mob: (def.mob).and_then(|mob| mob.checked(height, source, errors)),
        mind: None,
        loot: def.loot,
        signs: resolve_signs(def.signs, presented, source, errors),
        projectile: (def.projectile).filter(|projectile| projectile.is_right(source, errors)),
        xp_orb: def.xp_orb.filter(|orb| valid_orb(orb, source, errors)),
        dummy: def.dummy.filter(|dummy| {
            let valid = dummy.health.is_finite()
                && dummy.health >= 1.0
                && (0.0..=1.0).contains(&dummy.knockback_resistance);
            if !valid {
                errors.push(PackError::invalid(
                    source,
                    "dummy: health at least 1, knockback_resistance between 0 and 1",
                ));
            }
            valid
        }),
    })
}

struct Look {
    boxes: Vec<ModelBox>,
    texture: TextureId,
    rig: Option<RigId>,
}

/// A resource pack may break a rig: the species stays in the game, as a box of its size
/// with the missing texture.
fn rigged(
    rig: &Identifier,
    rigs: &Registry<RigId, Rig>,
    (width, height): (f64, f64),
    source: &Path,
    errors: &mut Vec<PackError>,
) -> Look {
    let found = rigs.key(rig);
    if found.is_none() {
        errors.push(PackError::invalid(source, format!("unknown rig `{rig}`")));
    }
    let half = ((width * 8.0) as i32).max(1);
    let stand_in = ModelBox {
        from: (-half, 0, -half),
        to: (half, ((height * 16.0) as i32).max(1), half),
    };
    Look {
        boxes: if found.is_none() {
            vec![stand_in]
        } else {
            Vec::new()
        },
        texture: TextureId::MISSING,
        rig: found,
    }
}

fn valid_orb(orb: &XpOrbDef, source: &Path, errors: &mut Vec<PackError>) -> bool {
    let valid = [orb.attract_radius, orb.pickup_radius, orb.merge_radius]
        .iter()
        .all(|r| r.is_finite() && (0.0..=16.0).contains(r))
        && orb.attract_speed.is_finite()
        && (0.0..=1.0).contains(&orb.attract_speed)
        && orb.merge_period > 0
        && orb.max_count > 0;
    if !valid {
        errors.push(PackError::invalid(
            source,
            "experience orb: radii between 0 and 16, attract_speed between 0 and 1, \
             merge_period and max_count above 0",
        ));
    }
    valid
}

fn valid_handling(handling: &BoatHandling, source: &Path, errors: &mut Vec<PackError>) -> bool {
    let valid = [
        handling.thrust,
        handling.reverse_thrust,
        handling.turn_speed,
        handling.draft,
    ]
    .iter()
    .all(|v| v.is_finite() && (0.0..=10.0).contains(v))
        && (0.0..1.0).contains(&handling.water_momentum)
        && handling.seat.is_finite()
        && handling.seat.abs() <= 2.0;
    if !valid {
        errors.push(PackError::invalid(
            source,
            "boat: speeds and draft between 0 and 10, water_momentum below 1, seat within 2",
        ));
    }
    valid
}
