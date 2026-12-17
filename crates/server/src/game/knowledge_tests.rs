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
    assert!(!studied(&w, "strata:compass"), "nothing hidden to study");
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

fn wear_pieces(w: &mut World, names: &[&str]) {
    for (slot, name) in strata_core::inventory::ARMOR.zip(names) {
        let stack = ItemStack::new(item(w, name), 1, &w.game.rules);
        w.game
            .with_inventory(|inventory, _| inventory.slots.slots[slot] = Some(stack));
    }
}

#[test]
fn a_set_bonus_reached_reveals_exactly_its_pieces_worn() {
    let mut w = survival();
    wear_pieces(&mut w, &["strata:leather_cap"]);
    wait(&mut w, 40);
    assert!(
        !studied(&w, "strata:leather_cap"),
        "one piece: no bonus yet"
    );
    wear_pieces(&mut w, &["strata:leather_cap", "strata:leather_tunic"]);
    wait(&mut w, 40);
    assert!(studied(&w, "strata:leather_cap") && studied(&w, "strata:leather_tunic"));
    assert!(!studied(&w, "strata:leather_pants"), "not worn");
    assert!(!studied(&w, "strata:iron_mail_coif"), "another set");
}

#[test]
fn a_rare_item_whose_recipe_is_known_stays_whole() {
    let mut w = survival();
    w.game.learn_recipes(&[recipe(&w, "strata:diamond_sword")]);
    open_study_table(&mut w, "strata:diamond_sword");
    let view = w.game.crafting_view().unwrap().study.unwrap();
    assert!(
        view.stats && !view.consumed,
        "only a recipe costs a rare item"
    );
    request(&mut w, InventoryRequest::Study);
    assert!(studied(&w, "strata:diamond_sword"));
    assert!(cell(&w).is_some(), "kept");
}

#[test]
fn only_a_piece_held_in_the_off_hand_counts_as_worn() {
    let mut w = survival();
    let per = w.content.knowledge.worn_ticks_per_use;
    for (name, uses) in [("strata:leather_cap", 1), ("strata:iron_sword", 0)] {
        let held = item(&w, name);
        let stack = ItemStack::new(held, 1, &w.game.rules);
        w.game.with_inventory(|inventory, _| {
            inventory.slots.slots[strata_core::inventory::OFFHAND] = Some(stack)
        });
        wait(&mut w, per);
        assert_eq!(w.game.studies().uses(held), uses, "{name}");
    }
}

#[test]
fn reading_a_page_while_all_is_known_says_so() {
    let mut w = survival();
    w.game.set_mode(GameMode::Creative);
    w.game.take_messages();
    let page = item(&w, "strata:recipe_page_orientation");
    hold(&mut w, Some(page));
    let slot = u16::try_from(w.game.selected()).unwrap();
    request(&mut w, InventoryRequest::ReadPage { slot });
    let told = (w.game.take_messages().iter())
        .any(|m| matches!(m, ServerMessage::Notice(n) if n.key == "knowledge-page-known"));
    assert!(told);
}
