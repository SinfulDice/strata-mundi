#![allow(clippy::unwrap_used)]

use super::tests::{World, block, hold, wait, world};
use super::*;
use strata_core::content::{ItemId, RecipeId};
use strata_core::discovery::Discovery;
use strata_core::inventory::ItemStack;
use strata_protocol::InventoryRequest;

fn item(w: &World, name: &str) -> ItemId {
    w.content.items.key(&name.parse().unwrap()).unwrap()
}

fn recipe(w: &World, name: &str) -> RecipeId {
    w.content.recipes.key(&name.parse().unwrap()).unwrap()
}

fn survival() -> World {
    let mut w = world();
    w.game.set_mode(GameMode::Survival);
    w.game.take_messages();
    w
}

fn request(w: &mut World, request: InventoryRequest) {
    w.game
        .inventory_request(&w.loader, request, &|item, _| item.0.to_string());
}

fn studied(w: &World, name: &str) -> bool {
    w.game.studies().studied.contains(&item(w, name))
}

fn told_studied(w: &mut World) -> bool {
    (w.game.take_messages().iter()).any(|m| matches!(m, ServerMessage::Studied(_)))
}

#[test]
fn the_starting_recipes_are_known() {
    let w = survival();
    for name in [
        "strata:oak_planks",
        "strata:stick",
        "strata:crafting_table",
        "strata:wooden_pickaxe",
        "strata:wooden_sword",
        "strata:stone_pickaxe",
        "strata:stone_axe",
        "strata:torch",
        "strata:chest",
        "strata:furnace",
        "strata:study_table",
    ] {
        assert!(w.game.knows(recipe(&w, name)), "{name}");
    }
    for name in ["strata:compass", "strata:rope", "strata:iron_pickaxe"] {
        assert!(!w.game.knows(recipe(&w, name)), "{name}");
    }
}

#[test]
fn an_item_is_understood_at_the_exact_number_of_uses_and_told_once() {
    let mut w = survival();
    let sword = item(&w, "strata:iron_sword");
    hold(&mut w, Some(sword));
    let needed = w.content.knowledge.uses_needed(sword);
    for _ in 1..needed {
        w.game.wear_held(1);
    }
    assert!(!studied(&w, "strata:iron_sword"));
    assert!(!told_studied(&mut w), "uses are never sent");
    w.game.wear_held(1);
    assert!(studied(&w, "strata:iron_sword"));
    assert!(told_studied(&mut w));
    w.game.wear_held(1);
    assert!(!told_studied(&mut w));
}

#[test]
fn worn_pieces_count_uses_while_worn() {
    let mut w = survival();
    let cap = item(&w, "strata:leather_cap");
    let stack = ItemStack::new(cap, 1, &w.game.rules);
    w.game.with_inventory(|inventory, _| {
        inventory.slots.slots[strata_core::inventory::ARMOR.start] = Some(stack)
    });
    let per = w.content.knowledge.worn_ticks_per_use;
    wait(&mut w, per * 2);
    assert_eq!(w.game.studies().uses(cap), 2);
}

#[test]
fn nothing_is_counted_while_everything_is_known() {
    let mut w = survival();
    w.game.set_discovery(Discovery::ALL_KNOWN);
    let held = item(&w, "strata:iron_sword");
    hold(&mut w, Some(held));
    w.game.wear_held(1);
    assert!(w.game.studies().uses.is_empty());
    assert!(w.game.all_stats_known());
    let mut c = survival();
    c.game.set_mode(GameMode::Creative);
    assert!(c.game.all_stats_known(), "creative knows everything");
}

#[test]
fn a_page_teaches_its_recipes_and_is_used_up() {
    let mut w = survival();
    let held = item(&w, "strata:recipe_page_orientation");
    hold(&mut w, Some(held));
    let slot = u16::try_from(w.game.selected()).unwrap();
    request(&mut w, InventoryRequest::ReadPage { slot });
    assert!(w.game.knows(recipe(&w, "strata:compass")));
    assert!(w.game.knows(recipe(&w, "strata:clock")));
    assert!(w.game.held_stack().is_none(), "used up");
    let held = item(&w, "strata:recipe_page_orientation");
    hold(&mut w, Some(held));
    request(&mut w, InventoryRequest::ReadPage { slot });
    assert!(w.game.held_stack().is_some(), "nothing new: the page stays");
}

fn open_study_table(w: &mut World, name: &str) {
    let pos = BlockPos::new(9, 64, 9);
    assert!(
        w.loader
            .set_block(pos, block(&w.content, "strata:study_table"))
    );
    assert!(w.game.open_block(&w.loader, pos));
    let stack = ItemStack::new(item(w, name), 1, &w.game.rules);
    if let Some(window) = w.game.ecs.crafts.get_mut(w.game.player) {
        window.grid.slots.slots[0] = Some(stack);
    }
    wait(w, 2);
}

fn cell(w: &World) -> Option<ItemStack> {
    let window = w.game.ecs.crafts.get(w.game.player).unwrap();
    window.grid.slots.slots[0].clone()
}

#[test]
fn the_study_table_reveals_a_common_item_and_keeps_it() {
    let mut w = survival();
    open_study_table(&mut w, "strata:compass");
    let view = w.game.crafting_view().unwrap().study.unwrap();
    assert!(
        !view.stats && !view.consumed,
        "a compass has no hidden numbers"
    );
    assert_eq!(view.recipes, vec![recipe(&w, "strata:compass")]);
    assert!(w.game.crafting_view().unwrap().result.is_none());
    request(&mut w, InventoryRequest::Study);
    assert!(w.game.knows(recipe(&w, "strata:compass")));
    assert!(studied(&w, "strata:compass"));
    assert!(cell(&w).is_some(), "kept");
    let again = w.game.crafting_view().unwrap().study.unwrap();
    assert!(!again.reveals_anything());
}

#[test]
fn the_study_table_destroys_a_rare_item() {
    let mut w = survival();
    open_study_table(&mut w, "strata:diamond_sword");
    assert!(w.game.crafting_view().unwrap().study.unwrap().consumed);
    request(&mut w, InventoryRequest::Study);
    assert!(w.game.knows(recipe(&w, "strata:diamond_sword")));
    assert!(studied(&w, "strata:diamond_sword"));
    assert!(cell(&w).is_none(), "destroyed");
}

#[test]
fn a_set_bonus_reached_reveals_its_pieces() {
    let mut w = survival();
    let set = w.content.worn.sets.first().unwrap().clone();
    let pieces: Vec<ItemId> = set.pieces.clone();
    let slots = strata_core::inventory::ARMOR;
    for (slot, &piece) in slots.zip(pieces.iter()) {
        let stack = ItemStack::new(piece, 1, &w.game.rules);
        w.game
            .with_inventory(|inventory, _| inventory.slots.slots[slot] = Some(stack));
    }
    wait(&mut w, 40);
    let studies = w.game.studies();
    assert!(pieces.iter().take(4).any(|p| studies.studied.contains(p)));
}
