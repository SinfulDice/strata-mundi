//! Entities as the clients know them.

use crate::Posture;
use serde::{Deserialize, Serialize};
use strata_core::content::{EntityTypeId, ItemId};
use strata_core::coords::BlockPos;
use strata_core::physics::{Handling, MountDef, Ride};

/// An entity as the network names it: stable while it lives, never reused by another.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
pub struct NetEntity(pub u64);

/// What a client needs to draw an entity other than its own player.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct EntityState {
    pub id: NetEntity,
    pub kind: EntityTypeId,
    /// Bottom centre.
    pub position: [f64; 3],
    /// Radians, 0 = north (-Z).
    pub yaw: f32,
    /// What a dropped item shows.
    pub item: Option<ItemId>,
    pub posture: Posture,
    /// Its size over that of its type (young ones are smaller).
    pub scale: f32,
    pub looks: Looks,
}

impl EntityState {
    /// An entity of its usual size, on the ground.
    pub fn new(id: NetEntity, kind: EntityTypeId, position: [f64; 3], yaw: f32) -> Self {
        Self {
            id,
            kind,
            position,
            yaw,
            item: None,
            posture: Posture::Standing,
            scale: 1.0,
            looks: Looks::default(),
        }
    }
}

/// What a player rides.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct MountView {
    pub entity: NetEntity,
    /// How a creature goes, for the client to foresee it; the server alone moves a boat.
    pub ride: Option<(Handling, Ride)>,
}

/// How one of a species looks beside its size.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct Looks {
    /// Drawn with the model of its young.
    pub young: bool,
    /// The colour of its coat (index in `Coat::colors`), unless shorn.
    pub coat: Option<u8>,
    /// It would take a meal from the hand now, or say why not.
    pub hungry: bool,
    /// It has an owner.
    pub tame: bool,
    pub leash: Option<LeashView>,
    /// Its skin (index in `Hides::kinds`).
    pub hide: Option<u8>,
    /// What it wears, by place.
    pub harness: [Option<ItemId>; MountDef::PLACES],
    pub helmet: Option<ItemId>,
    /// Light it gives beyond that of its species, if that glows.
    pub brighter: u8,
    /// Where its species lives: it hits harder.
    pub at_home: bool,
    /// Some of the effects it bears (place among `Survival::effects`).
    pub effects: [Option<u8>; Self::EFFECTS],
}

impl Looks {
    pub const EFFECTS: usize = 3;
}

/// The leash it is on, and what holds the other end.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct LeashView {
    pub item: ItemId,
    pub end: LeashEnd,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum LeashEnd {
    /// The player this is told to.
    Yours,
    Post(BlockPos),
}
