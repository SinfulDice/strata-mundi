use super::Entity;
use strata_core::companion::Order;
use strata_core::livestock::Gifts;

/// What raising a creature changes in it. Times are ages of the creature: they stand still
/// while it sleeps in the save.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct Rearing {
    /// Young until then; nothing once grown up.
    pub grown_at: Option<u32>,
    pub rests_until: u32,
    /// Fed, it looks for a mate until then.
    pub loves_until: u32,
    pub milked_until: u32,
    /// Index of its colour (`Coat::colors`).
    pub coat: Option<u8>,
    pub shorn: bool,
    /// The player fed it: the young to come is their doing.
    pub by_hand: bool,
    /// Another that looks for a mate, near enough.
    pub mate: Option<Entity>,
    /// It goes to food on the ground, when last looked at.
    pub hungry: bool,
    /// A meal from the hand would be eaten, or refused for want of room.
    pub takes_meals: bool,
    /// It lays then.
    pub lays_at: Option<u32>,
    /// Meals left before it takes an owner, once fed.
    pub trust_left: Option<u16>,
    /// It has an owner (`Mob::owner`).
    pub tame: bool,
    /// What its owner told it.
    pub order: Order,
    /// Who its owner sent it after; its order holds again once done.
    pub target: Option<Entity>,
    /// Seconds in a row it has been apart from its owner, near as they are.
    pub apart: u8,
    /// Index of its skin (`Hides::kinds`).
    pub hide: Option<u8>,
    pub gifts: Option<Gifts>,
    /// What the player found out about it (`SPEED`, `JUMP`, `HEALTH`, and the deeds).
    pub known: u8,
}

impl Rearing {
    pub const SPEED: u8 = 1;
    pub const JUMP: u8 = 2;
    pub const HEALTH: u8 = 4;
    pub const STRIKES: u8 = 8;
    pub const HEALS: u8 = 16;
    pub const TAUNTS: u8 = 32;
    pub const FETCHES: u8 = 64;
    pub const SHINES: u8 = 128;

    pub fn is_young(&self) -> bool {
        self.grown_at.is_some()
    }
}
