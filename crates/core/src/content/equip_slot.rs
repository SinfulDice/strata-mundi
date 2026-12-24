use serde::{Deserialize, Serialize};

/// Where a worn item goes: an armour slot, an accessory slot (two rings, an amulet, a
/// belt, a cloak) or the back (a backpack). Special boots go in the feet slot.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Deserialize, Serialize)]
pub enum EquipSlot {
    Head,
    Chest,
    Legs,
    Feet,
    Ring,
    Amulet,
    Belt,
    Cloak,
    Back,
}

impl EquipSlot {
    /// In the order of the armour slots.
    pub const ARMOR: [Self; 4] = [Self::Head, Self::Chest, Self::Legs, Self::Feet];
    /// In the order of the accessory slots.
    pub const ACCESSORIES: [Self; 5] = [
        Self::Ring,
        Self::Ring,
        Self::Amulet,
        Self::Belt,
        Self::Cloak,
    ];
    /// Pieces that may show another item instead, in the order of the look slots.
    pub const LOOKS: [Self; 5] = [Self::Head, Self::Chest, Self::Legs, Self::Feet, Self::Cloak];
    /// Those seen on who wears them, from the skin outwards.
    pub const SEEN: [Self; 8] = [
        Self::Legs,
        Self::Feet,
        Self::Chest,
        Self::Head,
        Self::Amulet,
        Self::Belt,
        Self::Cloak,
        Self::Back,
    ];
}
