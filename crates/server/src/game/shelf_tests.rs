//! Shelves and flower pots: what is put there comes back once, whatever happens.

use super::family_tests::lay;
use super::tests::{World, block, hold, mine, wait, world};
use super::*;
use strata_core::content::{Face, ItemId};
use strata_core::inventory::{DataValue, ItemStack};
use strata_core::raycast::RayHit;
use strata_protocol::BlockDisplay;

const GROUND: BlockPos = BlockPos { x: 11, y: 63, z: 8 };
const CELL: BlockPos = BlockPos { x: 11, y: 64, z: 8 };

fn item(w: &World, name: &str) -> ItemId {
    w.content.items.key(&name.parse().unwrap()).unwrap()
}

/// A shelf on the north side of a stone.
fn with_shelf() -> World {
    let mut w = world();
    let stone = block(&w.content, "strata:stone");
    (w.game).set_block(&mut w.loader, CELL, stone, &mut Vec::new());
    lay(&mut w, RayHit::middle(CELL, Face::West), "strata:oak_shelf");
    w.game.set_mode(GameMode::Survival);
    hold(&mut w, None);
    w
}

const SHELF: BlockPos = BlockPos { x: 10, y: 64, z: 8 };

fn give(w: &mut World, stack: ItemStack) {
    let inventory = w.game.ecs.inventories.get_mut(w.game.player).unwrap();
    *inventory.selected_slot_mut() = Some(stack);
}

/// A click on the place `index` of the shelf (along z: it hangs on an east side).
fn click(w: &mut World, pos: BlockPos, index: u8) {
    wait(w, 3);
    w.game.use_block(&mut w.loader, pos, [8, 8, 2 + index * 6]);
}

/// Everything of kind `kind` in the world: carried, lying around, on display.
fn count(w: &World, kind: ItemId) -> u32 {
    let carried = w.game.inventory().slots.slots;
    let shown = w
        .game
        .block_entities
        .values()
        .flat_map(|e| &e.container.slots);
    let on_ground = w.game.ecs.drops.iter().map(|(_, drop)| &drop.stack);
    (carried.iter().chain(shown).flatten().chain(on_ground))
        .filter(|stack| stack.item == kind)
        .map(|stack| u32::from(stack.count))
        .sum()
}

fn shown(w: &World, pos: BlockPos) -> Vec<Option<ItemId>> {
    match w.game.column_displays(&w.loader, pos.column()).pop() {
        Some(ServerMessage::BlockShows {
            display: Some(BlockDisplay::Items(items)),
            ..
        }) => items,
        _ => Vec::new(),
    }
}

#[test]
fn each_place_takes_one_and_gives_it_back() {
    let mut w = with_shelf();
    let apple = item(&w, "strata:apple");
    let apples = ItemStack::new(apple, 5, &w.game.rules);
    give(&mut w, apples);
    click(&mut w, SHELF, 0);
    click(&mut w, SHELF, 2);
    assert_eq!(shown(&w, SHELF), [Some(apple), None, Some(apple)]);
    assert_eq!(count(&w, apple), 5);
    click(&mut w, SHELF, 0);
    assert_eq!(shown(&w, SHELF), [None, None, Some(apple)]);
    assert_eq!(count(&w, apple), 5);
    click(&mut w, SHELF, 2);
    assert!(w.game.block_entities.is_empty());
    assert_eq!(count(&w, apple), 5);
}

#[test]
fn an_item_keeps_its_wear_and_data() {
    let mut w = with_shelf();
    let sword = item(&w, "strata:iron_sword");
    let mut stack = ItemStack::new(sword, 1, &w.game.rules);
    stack.durability = Some(7);
    stack
        .data
        .set("strata:note".parse().unwrap(), DataValue::Int(3));
    give(&mut w, stack.clone());
    click(&mut w, SHELF, 1);
    hold(&mut w, None);
    click(&mut w, SHELF, 1);
    let slots = w.game.inventory().slots.slots;
    assert!(slots.iter().flatten().any(|s| *s == stack));
}

#[test]
fn a_shelf_losing_its_wall_or_broken_spills_what_it_held() {
    for by_hand in [false, true] {
        let mut w = with_shelf();
        let apple = item(&w, "strata:apple");
        let apples = ItemStack::new(apple, 2, &w.game.rules);
        give(&mut w, apples);
        click(&mut w, SHELF, 0);
        click(&mut w, SHELF, 1);
        if by_hand {
            mine(&mut w, SHELF);
        } else {
            (w.game).set_block(&mut w.loader, CELL, BlockId::AIR, &mut Vec::new());
        }
        assert!(w.game.block_entities.is_empty());
        assert_eq!(count(&w, apple), 2);
        assert_eq!(count(&w, item(&w, "strata:oak_shelf")), 1);
    }
}

#[test]
fn a_pot_takes_plants_only_and_gives_them_back() {
    let mut w = world();
    lay(
        &mut w,
        RayHit::middle(GROUND, Face::Up),
        "strata:flower_pot",
    );
    w.game.set_mode(GameMode::Survival);
    let (poppy, apple) = (item(&w, "strata:poppy"), item(&w, "strata:apple"));
    hold(&mut w, Some(apple));
    click(&mut w, CELL, 0);
    assert!(shown(&w, CELL).is_empty());
    for plant in w.content.potted_plants().to_vec() {
        hold(&mut w, Some(plant));
        click(&mut w, CELL, 0);
        assert_eq!(shown(&w, CELL), [Some(plant)]);
        assert_eq!(count(&w, plant), 1);
        click(&mut w, CELL, 0);
        assert_eq!(count(&w, plant), 1);
    }
    hold(&mut w, Some(poppy));
    click(&mut w, CELL, 0);
    hold(&mut w, None);
    mine(&mut w, CELL);
    assert_eq!(count(&w, poppy), 1);
    assert_eq!(count(&w, item(&w, "strata:flower_pot")), 1);
}

#[test]
fn every_flower_goes_in_a_pot() {
    let w = world();
    for name in ["poppy", "dandelion", "cornflower", "daisy", "lavender"] {
        let flower = item(&w, &format!("strata:{name}"));
        assert!(w.content.potted_plants().contains(&flower), "{name}");
    }
}

#[test]
fn adventurers_touch_nothing_on_display() {
    let mut w = with_shelf();
    let apple = item(&w, "strata:apple");
    let apples = ItemStack::new(apple, 1, &w.game.rules);
    give(&mut w, apples);
    click(&mut w, SHELF, 0);
    w.game.set_mode(GameMode::Adventure);
    click(&mut w, SHELF, 0);
    assert_eq!(shown(&w, SHELF), [Some(apple), None, None]);
}

#[test]
fn quick_deposit_leaves_shelves_alone() {
    let mut w = with_shelf();
    let apple = item(&w, "strata:apple");
    let apples = ItemStack::new(apple, 5, &w.content.items);
    give(&mut w, apples);
    click(&mut w, SHELF, 0);
    let request = strata_protocol::InventoryRequest::QuickDeposit;
    w.game
        .inventory_request(&w.loader, request, &|_, _| String::new());
    assert_eq!(shown(&w, SHELF), [Some(apple), None, None]);
    assert_eq!(count(&w, apple), 5);
}
