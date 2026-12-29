//! What lies on the ground: dropped items and experience orbs.

use crate::pack::PackError;
use serde::Deserialize;
use std::path::Path;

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

pub(super) fn valid_orb(orb: &XpOrbDef, source: &Path, errors: &mut Vec<PackError>) -> bool {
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
