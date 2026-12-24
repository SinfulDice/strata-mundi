use super::Entity;
use glam::DVec3;
use strata_core::content::EntityTypeId;

/// Something thrown, on its way.
#[derive(Debug, Clone)]
pub struct Projectile {
    pub kind: EntityTypeId,
    pub by: Entity,
    pub at: DVec3,
    /// Blocks per second.
    pub velocity: DVec3,
    pub damage: f32,
    /// Ticks left in the block it is planted in.
    pub left: Option<u32>,
    /// Ticks flown.
    pub age: u32,
}
