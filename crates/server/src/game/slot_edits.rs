//! What changes slots without moving the carried stack: a stack set in creative, a sort.

use super::Game;
use crate::loader::ColumnLoader;
use strata_core::content::ItemId;
use strata_core::inventory::{
    Area, ItemStack, MAIN, PLAYER_SLOTS, PlayerInventory, SortOrder, sort,
};

impl Game {
    pub(super) fn creative_set(&mut self, index: u16, stack: Option<ItemStack>) {
        let index = usize::from(index);
        let valid = index < PLAYER_SLOTS
            && self.is_creative()
            && self.pinned() != Some(index)
            && stack
                .as_ref()
                .is_none_or(|stack| self.bag_contents_valid(stack) && self.dye_valid(stack))
            && stack.as_ref().is_none_or(|stack| {
                stack.is_valid(&self.rules) && PlayerInventory::accepts(index, stack, &self.rules)
            });
        if valid {
            self.with_inventory(|inventory, _| inventory.slots.slots[index] = stack);
        }
    }

    pub(super) fn sort(
        &mut self,
        loader: &ColumnLoader,
        area: Area,
        order: SortOrder,
        name: &dyn Fn(ItemId) -> String,
    ) {
        let left = self.with_window(loader, |window, rules| {
            let key = |item: ItemId| match order {
                SortOrder::Type => (
                    rules
                        .item_category(item)
                        .map_or_else(String::new, ToString::to_string),
                    item.0,
                ),
                SortOrder::Name => (name(item).to_lowercase(), item.0),
            };
            let storage = match window.policy {
                None => window.open.as_deref().map(|open| 0..open.len()),
                Some(policy) => policy.storage(),
            };
            match (area, window.open.as_deref_mut(), storage) {
                (Area::Player, _, _) => {
                    let locked = window.player.locked.clone();
                    sort(&mut window.player.slots, MAIN, &locked, rules, key)
                }
                (Area::Open, Some(open), Some(range)) => sort(open, range, &[], rules, key),
                (Area::Open | Area::Craft | Area::CraftResult, _, _) => Vec::new(),
            }
        });
        self.throw_all(left);
    }
}
