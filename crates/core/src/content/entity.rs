//! Entity types (`entities/<name>.ron`) and the box models that draw them
//! (`models/<name>.ron`).

use super::registry::{EntityTypeId, Registry, TextureId};
use super::textures::TextureLibrary;
use crate::id::Identifier;
use crate::pack::{PackError, PackSet, Sourced};
use crate::physics::{BoatHandling, BoxSize};
use serde::Deserialize;
use std::collections::BTreeMap;
use std::path::Path;

/// Largest model coordinate, in sixteenths of a block from the entity's origin.
const MAX_MODEL_EXTENT: i32 = 64;
const MAX_BOXES: usize = 64;

/// An entity type as written in the pack.
#[derive(Debug, Clone, Deserialize)]
#[serde(rename = "Entity", deny_unknown_fields)]
pub struct EntityDef {
    pub model: Identifier,
    /// Texture painted on every face of the model (repeated every block).
    pub texture: Identifier,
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

/// `models/<name>.ron`: boxes in sixteenths of a block, around the entity's origin
/// (bottom centre); the model's front is towards -Z (north at yaw 0).
#[derive(Debug, Clone, Deserialize)]
#[serde(rename = "Model", deny_unknown_fields)]
struct ModelDef {
    boxes: Vec<ModelBox>,
}

#[derive(Debug, Clone, Copy, PartialEq, Deserialize)]
pub struct ModelBox {
    pub from: (i32, i32, i32),
    pub to: (i32, i32, i32),
}

impl ModelBox {
    fn is_valid(&self) -> bool {
        let (from, to) = (
            [self.from.0, self.from.1, self.from.2],
            [self.to.0, self.to.1, self.to.2],
        );
        from.iter()
            .zip(&to)
            .all(|(&a, &b)| a < b && a.abs() <= MAX_MODEL_EXTENT && b.abs() <= MAX_MODEL_EXTENT)
    }
}

/// A loaded entity type.
#[derive(Debug, Clone, PartialEq)]
pub struct EntityType {
    pub boxes: Vec<ModelBox>,
    pub texture: TextureId,
    pub size: BoxSize,
    pub boat: Option<BoatHandling>,
    pub dropped_item: Option<DroppedItemDef>,
    pub xp_orb: Option<XpOrbDef>,
    pub dummy: Option<DummyDef>,
}

pub(super) fn load_entities(
    packs: &PackSet,
    textures: &TextureLibrary,
    errors: &mut Vec<PackError>,
) -> Registry<EntityTypeId, EntityType> {
    let models = load_models(packs, errors);
    let mut entities = Registry::default();
    for (id, Sourced { value, source }) in packs.layered::<EntityDef>("entities", errors) {
        let Some(entity) = entity_type(value, &models, textures, &source, errors) else {
            continue;
        };
        if entities.insert(id, entity).is_none() {
            errors.push(PackError::invalid(&source, "too many entity types"));
        }
    }
    entities
}

fn entity_type(
    def: EntityDef,
    models: &BTreeMap<Identifier, Vec<ModelBox>>,
    textures: &TextureLibrary,
    source: &Path,
    errors: &mut Vec<PackError>,
) -> Option<EntityType> {
    let Some(boxes) = models.get(&def.model) else {
        errors.push(PackError::invalid(
            source,
            format!("unknown model `{}`", def.model),
        ));
        return None;
    };
    let (width, height) = def.size;
    let sized = |v: f64| v.is_finite() && (0.1..=4.0).contains(&v);
    if !sized(width) || !sized(height) {
        errors.push(PackError::invalid(
            source,
            "size must be between 0.1 and 4 blocks",
        ));
        return None;
    }
    let texture = textures.layer(&def.texture).unwrap_or_else(|| {
        errors.push(PackError::invalid(
            source,
            format!("unknown texture `{}`", def.texture),
        ));
        TextureId::MISSING
    });
    Some(EntityType {
        boxes: boxes.clone(),
        texture,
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

fn load_models(
    packs: &PackSet,
    errors: &mut Vec<PackError>,
) -> BTreeMap<Identifier, Vec<ModelBox>> {
    let mut models = BTreeMap::new();
    for (id, Sourced { value, source }) in packs.layered::<ModelDef>("models", errors) {
        let valid = !value.boxes.is_empty()
            && value.boxes.len() <= MAX_BOXES
            && value.boxes.iter().all(ModelBox::is_valid);
        if valid {
            models.insert(id, value.boxes);
        } else {
            errors.push(PackError::invalid(
                &source,
                format!(
                    "a model has 1 to {MAX_BOXES} boxes, `from` below `to`, \
                     coordinates within ±{MAX_MODEL_EXTENT}"
                ),
            ));
        }
    }
    models
}
