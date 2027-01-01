use super::Entity;
use glam::DVec3;
use strata_core::content::EntityTypeId;
use strata_core::inventory::ItemStack;

/// Something thrown, on its way.
#[derive(Debug, Clone)]
pub struct Projectile {
    pub kind: EntityTypeId,
    pub by: Entity,
    pub at: DVec3,
    /// Blocks per second.
    pub velocity: DVec3,
    pub damage: f32,
    /// Share of its knockback: that a bow was drawn by.
    pub power: f32,
    /// What the player who shot it takes back once it is planted. Never lost: it falls as
    /// an item when it cannot stay.
    pub item: Option<ItemStack>,
    /// Ticks left in the block it is planted in.
    pub left: Option<u32>,
    /// Ticks flown.
    pub age: u32,
}
