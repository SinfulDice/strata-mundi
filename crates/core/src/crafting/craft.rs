//! Taking what the grid makes: one craft into the carried stack, or as many as fit into
//! the inventory (shift click). Each craft uses one item of every filled cell.

use super::matching::{GridItems, Recipes};
use crate::book::Book;
use crate::content::{ItemId, RecipeId};
use crate::dye_mix::DyeMix;
use crate::inventory::{Click, CraftGrid, HOTBAR, ItemRules, ItemStack, MAIN, Window, clear_empty};

/// Crafts in one shift click at most (a full grid of full stacks).
const MAX_REPEATS: u32 = 64 * 9;

/// What a click on the result did.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Crafted {
    pub recipe: RecipeId,
    pub times: u32,
    /// Remainders that fitted nowhere, to be thrown.
    pub thrown: Vec<ItemStack>,
}

/// The recipe laid in `grid`, if any.
pub fn grid_recipe(recipes: &Recipes, grid: &CraftGrid) -> Option<RecipeId> {
    let items = grid.items();
    recipes.find(GridItems {
        side: usize::from(grid.side),
        cells: &items,
    })
}

/// What the grid would make now (nothing for a copy of a book copied too often).
pub fn grid_result(
    recipes: &Recipes,
    grid: &CraftGrid,
    rules: &impl ItemRules,
) -> Option<ItemStack> {
    let recipe = recipes.get(grid_recipe(recipes, grid)?)?;
    let mut made = ItemStack::new(recipe.result, recipe.count, rules);
    if recipe.copies {
        let original = copied_stack(grid, recipe.result)?;
        let mut book = Book::read(&original.data);
        if !book.copyable() {
            return None;
        }
        book.generation += 1;
        book.write(&mut made.data);
    }
    dye_like(&mut made, grid.slots.slots.iter().flatten(), rules);
    Some(made)
}

/// Equipment made from a dyed piece keeps its colour.
pub(crate) fn dye_like<'a>(
    made: &mut ItemStack,
    used: impl Iterator<Item = &'a ItemStack>,
    rules: &impl ItemRules,
) {
    if !rules.takes_dye(made.item) {
        return;
    }
    let mut dyes = used
        .filter(|stack| rules.takes_dye(stack.item))
        .map(|stack| DyeMix::read_from(&stack.data));
    if let Some(mix) = dyes.find(|mix| !mix.is_empty()) {
        mix.write_to(&mut made.data);
    }
}

/// The grid's stack a copy recipe copies (it stays in the grid).
fn copied_stack(grid: &CraftGrid, item: ItemId) -> Option<&ItemStack> {
    grid.slots
        .slots
        .iter()
        .flatten()
        .find(|stack| stack.item == item)
}

/// A click on the result slot. `None` when nothing was crafted.
pub fn take_result(
    window: &mut Window<'_>,
    recipes: &Recipes,
    click: Click,
    rules: &impl ItemRules,
) -> Option<Crafted> {
    let grid = window.craft.as_deref()?;
    let recipe = grid_recipe(recipes, grid)?;
    let made = grid_result(recipes, grid, rules)?;
    let kept = (recipes.get(recipe)).and_then(|r| r.copies.then_some(r.result));
    let mut thrown = Vec::new();
    let times = match click {
        Click::Primary | Click::Secondary => {
            if !into_cursor(window, made, rules) {
                return None;
            }
            consume(window, rules, kept, &mut thrown);
            1
        }
        Click::Transfer => {
            let mut times = 0;
            while times < MAX_REPEATS
                && window
                    .craft
                    .as_deref()
                    .and_then(|g| grid_recipe(recipes, g))
                    == Some(recipe)
                && into_inventory(window, made.clone(), rules)
            {
                consume(window, rules, kept, &mut thrown);
                times += 1;
            }
            times
        }
        _ => 0,
    };
    (times > 0).then_some(Crafted {
        recipe,
        times,
        thrown,
    })
}

pub(crate) fn into_cursor(
    window: &mut Window<'_>,
    made: ItemStack,
    rules: &impl ItemRules,
) -> bool {
    match &mut window.player.cursor {
        None => {
            window.player.cursor = Some(made);
            true
        }
        Some(carried)
            if carried.stacks_with(&made)
                && carried.count + made.count <= rules.max_stack(made.item) =>
        {
            carried.count += made.count;
            true
        }
        Some(_) => false,
    }
}

/// Puts the whole result in the inventory, or nothing at all (the room is counted
/// first, without copying the inventory).
pub(crate) fn into_inventory(
    window: &mut Window<'_>,
    made: ItemStack,
    rules: &impl ItemRules,
) -> bool {
    let max = u32::from(rules.max_stack(made.item));
    let room: u32 = HOTBAR
        .chain(MAIN)
        .map(|index| match window.player.slots.get(index) {
            None => max,
            Some(held) if held.stacks_with(&made) => max.saturating_sub(u32::from(held.count)),
            Some(_) => 0,
        })
        .sum();
    if room < u32::from(made.count) {
        return false;
    }
    window.player.give(made, rules).is_none()
}

/// One item off every filled cell but the copied one (`kept`, a copy recipe); a
/// remainder takes the emptied cell, or goes to the inventory when the cell still holds
/// something.
fn consume(
    window: &mut Window<'_>,
    rules: &impl ItemRules,
    mut kept: Option<ItemId>,
    thrown: &mut Vec<ItemStack>,
) {
    let Some(grid) = window.craft.as_deref_mut() else {
        return;
    };
    let mut leftovers = Vec::new();
    for slot in &mut grid.slots.slots {
        let Some(stack) = slot.as_mut() else {
            continue;
        };
        if kept == Some(stack.item) {
            kept = None;
            continue;
        }
        let item = stack.item;
        stack.count -= 1;
        clear_empty(slot);
        if let Some(left) = rules.remainder(item) {
            let left = ItemStack::new(left, 1, rules);
            match slot {
                None => *slot = Some(left),
                Some(_) => leftovers.push(left),
            }
        }
    }
    for stack in leftovers {
        thrown.extend(window.player.give(stack, rules));
    }
}
