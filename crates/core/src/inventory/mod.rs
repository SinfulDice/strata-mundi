//! Item stacks, containers and the player's inventory, with the rules of every click.
//! Pure logic: the server applies it, the tests check it.

mod click;
mod container;
mod craft_grid;
mod looks;
mod sort;
mod stack;

pub use click::{Area, Click, SlotPolicy, SlotRef, Window};
pub use container::{
    ACCESSORIES, ARMOR, BACK, Container, HOTBAR, MAIN, OFFHAND, PLAYER_SLOTS, PlayerInventory,
    slot_equip, worn_slots,
};
pub use craft_grid::CraftGrid;
pub use looks::{LOOKS, slot_look};
pub use sort::{SortOrder, deposit_matching, sort};
pub use stack::{
    DataValue, DurabilityMode, ItemData, ItemRules, ItemStack, clear_empty, wear_slot,
};

#[cfg(test)]
mod tests;
