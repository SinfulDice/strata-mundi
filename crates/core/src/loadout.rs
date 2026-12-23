//! What a player of a given stage of the game carries (`loadouts/<stage>.ron`): given by
//! `/kit`, and to the characters of the test worlds.

use crate::content::{EquipSlot, Item, ItemId, Registry};
use crate::id::Identifier;
use crate::inventory::{
    ItemRules, ItemStack, OFFHAND, PLAYER_SLOTS, PlayerInventory, slot_equip, worn_slots,
};
use crate::pack::{PackError, PackSet, Sourced};
use serde::Deserialize;
use std::collections::BTreeMap;
use std::path::Path;

/// More than this is a typo: a full inventory of stacks of 64.
const MAX_COUNT: u16 = 64 * 36;

#[derive(Debug, Clone, Deserialize)]
#[serde(rename = "Loadout", deny_unknown_fields)]
struct LoadoutDef {
    /// Put on: armour, accessories, a backpack.
    #[serde(default)]
    worn: Vec<Identifier>,
    #[serde(default)]
    off_hand: Option<(Identifier, u16)>,
    /// In the hotbar, then in the inventory.
    #[serde(default)]
    items: Vec<(Identifier, u16)>,
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Loadout {
    pub worn: Vec<ItemId>,
    pub off_hand: Option<(ItemId, u16)>,
    pub items: Vec<(ItemId, u16)>,
}

impl Loadout {
    /// Puts the worn pieces in their free slots and the rest in the inventory; nothing
    /// already there is replaced. Returns what did not fit.
    pub fn equip(&self, inventory: &mut PlayerInventory, rules: &impl ItemRules) -> Vec<ItemStack> {
        let mut left = Vec::new();
        for &item in &self.worn {
            let free = (0..PLAYER_SLOTS).find(|&slot| {
                let fits = rules.equip(item).is_some() && slot_equip(slot) == rules.equip(item);
                fits && inventory.slots.get(slot).is_none()
            });
            let stack = ItemStack::new(item, 1, rules);
            match free.and_then(|slot| inventory.slots.slots.get_mut(slot)) {
                Some(slot) => *slot = Some(stack),
                None => left.extend(inventory.give(stack, rules)),
            }
        }
        if let Some((item, count)) = self.off_hand {
            let stack = ItemStack::new(item, count, rules);
            match inventory.slots.slots.get_mut(OFFHAND) {
                Some(slot @ None) => *slot = Some(stack),
                _ => left.extend(inventory.give(stack, rules)),
            }
        }
        for &(item, count) in &self.items {
            for stack in stacks_of(item, count, rules) {
                left.extend(inventory.give(stack, rules));
            }
        }
        left
    }

    /// The armour it wears, one piece per slot.
    pub fn armor(&self, items: &Registry<ItemId, Item>) -> Vec<ItemId> {
        let armor = |&item: &ItemId| items.get(item).is_some_and(|i| i.gear.armor.is_some());
        self.worn.iter().copied().filter(armor).collect()
    }
}

/// `count` of `item`, in stacks as full as they may be.
fn stacks_of(item: ItemId, count: u16, rules: &impl ItemRules) -> Vec<ItemStack> {
    let max = rules.max_stack(item).max(1);
    let full = usize::from(count / max);
    let rest = count % max;
    (std::iter::repeat_n(max, full))
        .chain((rest > 0).then_some(rest))
        .map(|part| ItemStack::new(item, part, rules))
        .collect()
}

pub(crate) fn load_loadouts(
    packs: &PackSet,
    items: &Registry<ItemId, Item>,
    errors: &mut Vec<PackError>,
) -> BTreeMap<Identifier, Loadout> {
    packs
        .layered::<LoadoutDef>("loadouts", errors)
        .into_iter()
        .map(|(id, Sourced { value, source })| (id, resolve(value, items, &source, errors)))
        .collect()
}

/// Unknown or misplaced items are reported and left out; the rest of the loadout stays.
fn resolve(
    def: LoadoutDef,
    items: &Registry<ItemId, Item>,
    source: &Path,
    errors: &mut Vec<PackError>,
) -> Loadout {
    let mut known = |id: &Identifier| {
        let item = items.key(id);
        if item.is_none() {
            errors.push(PackError::invalid(source, format!("unknown item `{id}`")));
        }
        item
    };
    let worn: Vec<ItemId> = def.worn.iter().filter_map(&mut known).collect();
    let mut counted = |(id, count): &(Identifier, u16)| Some((known(id)?, *count));
    let off_hand = def.off_hand.as_ref().and_then(&mut counted);
    let carried: Vec<(ItemId, u16)> = def.items.iter().filter_map(&mut counted).collect();
    for error in check(&worn, off_hand, &carried, items) {
        errors.push(PackError::invalid(source, error));
    }
    let bounded = |(item, count): (ItemId, u16)| (item, count.clamp(1, MAX_COUNT));
    Loadout {
        worn,
        off_hand: off_hand.map(|(item, count)| {
            let max = items.max_stack(item).max(1);
            (item, count.clamp(1, max))
        }),
        items: carried.into_iter().map(bounded).collect(),
    }
}

fn check(
    worn: &[ItemId],
    off_hand: Option<(ItemId, u16)>,
    carried: &[(ItemId, u16)],
    items: &Registry<ItemId, Item>,
) -> Vec<String> {
    let name = |item: ItemId| items.identifier(item).map(ToString::to_string);
    let named = |item: ItemId| name(item).unwrap_or_default();
    let slots = |equip: EquipSlot| {
        let all = worn_slots().chain([crate::inventory::BACK]);
        all.filter(|&slot| slot_equip(slot) == Some(equip)).count()
    };
    let mut errors = Vec::new();
    let mut used: Vec<EquipSlot> = Vec::new();
    for &item in worn {
        match items.equip(item) {
            Some(equip) if used.iter().filter(|&&u| u == equip).count() < slots(equip) => {
                used.push(equip);
            }
            Some(_) => errors.push(format!("worn: no slot left for `{}`", named(item))),
            None => errors.push(format!("worn: `{}` cannot be worn", named(item))),
        }
    }
    if let Some((item, count)) = off_hand
        && !(1..=items.max_stack(item)).contains(&count)
    {
        errors.push(format!("off_hand: one stack of `{}` at most", named(item)));
    }
    for &(item, count) in carried {
        if !(1..=MAX_COUNT).contains(&count) {
            errors.push(format!("`{}`: 1 to {MAX_COUNT}", named(item)));
        }
    }
    errors
}

#[cfg(test)]
#[path = "loadout_tests.rs"]
mod tests;
