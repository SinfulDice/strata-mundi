//! The entities of a dimension in its save: boats, items on the ground, experience orbs,
//! arrows, training dummies.

use super::Persistence;
use crate::game::{Game, SavedFlight, SavedLoot};
use crate::save::{EntitiesData, SavedArrow, SavedBoat, SavedDrop, SavedDummy, SavedOrb};
use glam::DVec3;
use strata_core::content::EntityTypeId;
use strata_core::dimension::DimensionId;
use strata_core::physics::{BoatBody, ItemBody};

impl Persistence {
    /// Boats saved in `dimension`; those whose type is gone (pack removed) are dropped.
    pub fn boats(&self, dimension: &DimensionId) -> Vec<Option<(EntityTypeId, BoatBody)>> {
        let data = self.entities_data(dimension);
        let entities = &self.content.entities;
        data.boats
            .into_iter()
            .map(|boat| {
                let kind = entities.key(&boat.kind)?;
                let position = DVec3::from_array(boat.position);
                let usable = position.is_finite() && boat.yaw.is_finite();
                usable.then(|| (kind, BoatBody::at(position, boat.yaw)))
            })
            .collect()
    }

    /// Items on the ground saved in `dimension`; unknown items are dropped.
    pub fn drops(&self, dimension: &DimensionId) -> Vec<SavedLoot> {
        let items = &self.content.items;
        self.entities_data(dimension)
            .items
            .into_iter()
            .filter_map(|drop| {
                let position = DVec3::from_array(drop.position);
                let stack = drop.stack.to_stack(items)?;
                Some((
                    stack,
                    ItemBody::at(position, DVec3::ZERO),
                    drop.age,
                    drop.thrown,
                ))
            })
            .collect()
    }

    /// The player's arrows saved in `dimension`. One whose entity is gone is still an item.
    pub fn arrows(&self, dimension: &DimensionId) -> Vec<SavedFlight> {
        let content = &self.content;
        (self.entities_data(dimension).arrows.into_iter())
            .filter_map(|arrow| {
                let item = arrow.item.to_stack(&content.items)?;
                let own = (content.items.get(item.item)?.ammo).map(|ammo| ammo.projectile);
                Some(SavedFlight {
                    kind: content.entities.key(&arrow.kind).or(own)?,
                    at: DVec3::from_array(arrow.position),
                    velocity: DVec3::from_array(arrow.velocity),
                    damage: arrow.damage,
                    item,
                    left: arrow.left,
                    age: arrow.age,
                })
            })
            .collect()
    }

    /// Experience orbs saved in `dimension`: points, body, age.
    pub fn orbs(&self, dimension: &DimensionId) -> Vec<(u32, ItemBody, u32)> {
        let orbs = self.entities_data(dimension).orbs.into_iter();
        orbs.map(|orb| {
            let body = ItemBody::at(DVec3::from_array(orb.position), DVec3::ZERO);
            (orb.points, body, orb.age)
        })
        .collect()
    }

    /// Training dummies saved in `dimension`; those whose type is gone are dropped.
    pub fn dummies(&self, dimension: &DimensionId) -> Vec<(EntityTypeId, DVec3, f32)> {
        let entities = &self.content.entities;
        (self.entities_data(dimension).dummies.into_iter())
            .filter_map(|dummy| {
                let kind = entities.key(&dummy.kind)?;
                Some((kind, DVec3::from_array(dummy.position), dummy.yaw))
            })
            .collect()
    }

    fn entities_data(&self, dimension: &DimensionId) -> EntitiesData {
        let Some(folder) = &self.folder else {
            return EntitiesData::default();
        };
        folder.read_entities(dimension).unwrap_or_else(|error| {
            tracing::error!(%error, "entities unreadable: none loaded");
            EntitiesData::default()
        })
    }

    pub(super) fn entities_to_save(&self, game: &Game) -> (EntitiesData, Option<usize>) {
        let (boats, seat) = game.saved_boats();
        let entities = &self.content.entities;
        let boats = boats
            .into_iter()
            .filter_map(|(kind, body)| {
                Some(SavedBoat {
                    kind: entities.identifier(kind)?.clone(),
                    position: body.position.to_array(),
                    yaw: body.yaw,
                })
            })
            .collect();
        let items = &self.content.items;
        let drops = game
            .saved_drops()
            .into_iter()
            .filter_map(|(stack, body, age, thrown)| {
                Some(SavedDrop {
                    stack: crate::save::SavedStack::from_stack(&stack, items)?,
                    position: body.position.to_array(),
                    age,
                    thrown,
                })
            })
            .collect();
        let orbs = (game.saved_orbs().into_iter())
            .map(|(points, body, age)| SavedOrb {
                points,
                position: body.position.to_array(),
                age,
            })
            .collect();
        let arrows = (game.saved_flights().into_iter())
            .filter_map(|flight| {
                Some(SavedArrow {
                    kind: entities.identifier(flight.kind)?.clone(),
                    item: crate::save::SavedStack::from_stack(&flight.item, items)?,
                    position: flight.at.to_array(),
                    velocity: flight.velocity.to_array(),
                    damage: flight.damage,
                    left: flight.left,
                    age: flight.age,
                })
            })
            .collect();
        let dummies = (game.saved_dummies().into_iter())
            .filter_map(|(kind, position, yaw)| {
                Some(SavedDummy {
                    kind: entities.identifier(kind)?.clone(),
                    position: position.to_array(),
                    yaw,
                })
            })
            .collect();
        (
            EntitiesData {
                boats,
                items: drops,
                orbs,
                arrows,
                dummies,
            },
            seat,
        )
    }
}
