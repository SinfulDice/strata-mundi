//! Clicks in the crafting grid and the recipe book: nothing is lost nor made.

use super::tests::*;
use super::*;
use crate::content::ItemId;
use crate::inventory::{Click, CraftGrid, ItemStack, PlayerInventory, Window};

fn stack(item: ItemId, count: u16) -> ItemStack {
    ItemStack::new(item, count, &items())
}

fn grid(side: u8, cells: &[(usize, ItemStack)]) -> CraftGrid {
    let mut grid = CraftGrid::new(side);
    for (index, stack) in cells {
        grid.slots.slots[*index] = Some(stack.clone());
    }
    grid
}

fn total(player: &PlayerInventory, grid: &CraftGrid, item: ItemId) -> u32 {
    let carried = player.cursor.iter().filter(|s| s.item == item);
    player.slots.count(item)
        + grid.slots.count(item)
        + carried.map(|s| u32::from(s.count)).sum::<u32>()
}

#[test]
fn a_click_crafts_once_into_the_carried_stack() {
    let (recipes, items) = (recipes(), items());
    let mut player = PlayerInventory::default();
    let mut grid = grid(2, &[(0, stack(OAK, 3)), (2, stack(BIRCH, 1))]);
    let mut window = Window {
        player: &mut player,
        open: None,
        craft: Some(&mut grid),
        policy: None,
    };
    let crafted = take_result(&mut window, &recipes, Click::Primary, &items).unwrap();
    assert_eq!(crafted.times, 1);
    assert_eq!(window.player.cursor, Some(stack(STICK, 4)));
    assert!(
        take_result(&mut window, &recipes, Click::Primary, &items).is_none(),
        "birch used"
    );
    assert_eq!(grid.slots.get(0), Some(&stack(OAK, 2)));
    assert_eq!(grid.slots.get(2), None);
}

#[test]
fn shift_click_crafts_as_many_as_possible_and_keeps_every_item() {
    let (recipes, items) = (recipes(), items());
    let mut player = PlayerInventory::default();
    let mut grid = grid(2, &[(1, stack(LOG, 20))]);
    let mut window = Window {
        player: &mut player,
        open: None,
        craft: Some(&mut grid),
        policy: None,
    };
    let crafted = take_result(&mut window, &recipes, Click::Transfer, &items).unwrap();
    assert_eq!(crafted.times, 20);
    assert_eq!(player.slots.count(OAK), 80);
    assert!(grid.slots.is_empty());
}

#[test]
fn shift_click_stops_when_the_inventory_is_full() {
    let (recipes, items) = (recipes(), items());
    let mut player = PlayerInventory::default();
    for slot in player.slots.slots.iter_mut().take(36) {
        *slot = Some(stack(DIRT, 64));
    }
    player.slots.slots[3] = Some(stack(OAK, 56));
    let mut grid = grid(2, &[(0, stack(LOG, 5))]);
    let mut window = Window {
        player: &mut player,
        open: None,
        craft: Some(&mut grid),
        policy: None,
    };
    let crafted = take_result(&mut window, &recipes, Click::Transfer, &items).unwrap();
    assert_eq!(crafted.times, 2);
    assert_eq!(
        total(&player, &grid, LOG) * 4 + total(&player, &grid, OAK),
        5 * 4 + 56
    );
}

#[test]
fn remainders_stay_in_the_grid() {
    let (recipes, items) = (recipes(), items());
    let mut player = PlayerInventory::default();
    let mut grid = grid(
        3,
        &[
            (0, stack(DIRT, 4)),
            (4, stack(WATER, 1)),
            (8, stack(DIRT, 2)),
        ],
    );
    let mut window = Window {
        player: &mut player,
        open: None,
        craft: Some(&mut grid),
        policy: None,
    };
    let crafted = take_result(&mut window, &recipes, Click::Transfer, &items).unwrap();
    assert_eq!(crafted.times, 1, "the water is gone after one");
    assert!(crafted.thrown.is_empty());
    assert_eq!(grid.slots.get(4), Some(&stack(BUCKET, 1)));
    assert_eq!(player.slots.count(MUD), 2);
    assert_eq!(grid.slots.count(DIRT), 4);
}

#[test]
fn a_full_cursor_of_something_else_crafts_nothing() {
    let (recipes, items) = (recipes(), items());
    let mut player = PlayerInventory {
        cursor: Some(stack(DIRT, 1)),
        ..PlayerInventory::default()
    };
    let mut grid = grid(2, &[(0, stack(LOG, 1))]);
    let mut window = Window {
        player: &mut player,
        open: None,
        craft: Some(&mut grid),
        policy: None,
    };
    assert!(take_result(&mut window, &recipes, Click::Primary, &items).is_none());
    assert_eq!(grid.slots.count(LOG), 1);
}

#[test]
fn plans_count_what_the_inventory_holds() {
    let recipes = recipes();
    let table = recipes.get(recipes.key(&id("table")).unwrap()).unwrap();
    let held = [stack(OAK, 3), stack(BIRCH, 1)];
    let mut available = counts(held.iter());
    assert!(can_make(table, &mut available));
    assert_eq!(
        available,
        counts(held.iter()),
        "the counts are left as they were"
    );
    assert!(!can_make(table, &mut counts(held[..1].iter())));
    assert_eq!(plan(table, &mut available).unwrap().len(), 4);
}

#[test]
fn the_recipe_book_fills_the_grid_from_the_inventory() {
    let (recipes, items) = (recipes(), items());
    let torch = recipes.get(recipes.key(&id("torch")).unwrap()).unwrap();
    let mut player = PlayerInventory::default();
    player.slots.slots[0] = Some(stack(COAL, 3));
    player.slots.slots[10] = Some(stack(STICK, 5));
    let mut grid = grid(3, &[(4, stack(DIRT, 2))]);
    let mut window = Window {
        player: &mut player,
        open: None,
        craft: Some(&mut grid),
        policy: None,
    };
    assert!(fill(&mut window, torch, false, &items));
    assert_eq!(grid.slots.get(0), Some(&stack(COAL, 1)));
    assert_eq!(grid.slots.get(4), Some(&stack(STICK, 1)));
    assert_eq!(player.slots.count(DIRT), 2, "the grid's stacks went back");
    let mut window = Window {
        player: &mut player,
        open: None,
        craft: Some(&mut grid),
        policy: None,
    };
    assert!(fill(&mut window, torch, true, &items));
    assert_eq!(grid.slots.get(0), Some(&stack(COAL, 3)));
    assert_eq!(grid.slots.get(4), Some(&stack(STICK, 3)));
    assert_eq!(player.slots.count(STICK), 2);
    assert_eq!(player.slots.count(COAL), 0);
}

#[test]
fn the_recipe_book_changes_nothing_without_the_items_or_the_room() {
    let (recipes, items) = (recipes(), items());
    let mud = recipes.get(recipes.key(&id("mud")).unwrap()).unwrap();
    let mut player = PlayerInventory::default();
    player.slots.slots[0] = Some(stack(DIRT, 2));
    let mut grid = grid(3, &[(4, stack(WATER, 1))]);
    let before = (player.clone(), grid.clone());
    let mut window = Window {
        player: &mut player,
        open: None,
        craft: Some(&mut grid),
        policy: None,
    };
    assert!(
        fill(&mut window, mud, false, &items),
        "the water came back from the grid"
    );
    let mut small = CraftGrid::new(2);
    let mut window = Window {
        player: &mut before.0.clone(),
        open: None,
        craft: Some(&mut small),
        policy: None,
    };
    let three_by_three = shaped(3, vec![Some(Ingredient::item(DIRT)); 3], MUD, 1);
    assert!(!fill(&mut window, &three_by_three, false, &items));
    let mut window = Window {
        player: &mut PlayerInventory::default(),
        open: None,
        craft: Some(&mut before.1.clone()),
        policy: None,
    };
    assert!(
        !fill(&mut window, &three_by_three, false, &items),
        "nothing to lay"
    );
}
