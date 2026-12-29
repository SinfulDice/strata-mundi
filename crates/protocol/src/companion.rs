//! The companions of the player: what the client shows of them, and what it asks of them.

use crate::NetEntity;
use serde::{Deserialize, Serialize};
use strata_core::companion::{Order, Role};
use strata_core::content::EntityTypeId;

/// Which companion: those away have no entity.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum CompanionKey {
    Here(NetEntity),
    Away(u32),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum Whereabouts {
    Here,
    /// On its way back to its owner.
    Coming,
    /// At home until called.
    PutAway,
    /// Beaten, it gets better at home.
    Resting,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct CompanionView {
    pub key: CompanionKey,
    pub kind: EntityTypeId,
    pub role: Role,
    /// Percent of its full health.
    pub health: u8,
    pub order: Order,
    pub whereabouts: Whereabouts,
}

impl CompanionView {
    /// Going along with its owner, or about to.
    pub fn is_active(&self) -> bool {
        match self.whereabouts {
            Whereabouts::Here => self.order != Order::Stay,
            Whereabouts::Coming => true,
            Whereabouts::PutAway | Whereabouts::Resting => false,
        }
    }
}

/// Those near the player and those away.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct CompanionsView {
    pub list: Vec<CompanionView>,
    /// How many may go along at once.
    pub limit: u32,
}

/// What a player asks of their companions; the server checks and decides.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum CompanionRequest {
    /// `whom` alone, or those that go along (without any, those seated near).
    Order {
        whom: Option<CompanionKey>,
        order: Order,
        /// For `Attack`: who the player looks at; without it, who they last struck.
        target: Option<NetEntity>,
    },
    /// Blows the whistle in hand: all come, as many as may.
    Whistle,
    /// Sends one home, or calls it from there; a whistle must be carried.
    PutAway(CompanionKey),
    Call(CompanionKey),
}
