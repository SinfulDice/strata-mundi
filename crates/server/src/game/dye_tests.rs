#![allow(clippy::unwrap_used)]

use super::advancement_tests::{all_but, made};
use super::anvil_tests::{RESULT, SPOT, at_anvil, click, put, request, stack, upgrade_index};
use super::tests::{World, block, world};
use super::*;
use strata_core::dye_mix::DyeMix;
use strata_core::inventory::{Click, DataValue, ItemStack, SlotRef};
use strata_protocol::InventoryRequest;

const DYED_GEAR: &str = "strata:first_dyed_gear";
const FIRST_BANNER: &str = "strata:first_banner";

fn mix(dyes: &[&str]) -> DyeMix {
    DyeMix::new(dyes.iter().map(|dye| dye.parse().unwrap()))
}

fn dyed(w: &World, name: &str, dyes: &[&str]) -> ItemStack {
    let mut stack = stack(w, name, 1);
    mix(dyes).write_to(&mut stack.data);
    stack
}

/// At a loom, `laid` in its cells.
fn at_loom(laid: &[(&str, u16)]) -> World {
    let mut w = world();
    w.game.set_mode(GameMode::Survival);
    let loom = block(&w.content, "strata:banner_loom");
    assert!(w.loader.set_block(SPOT, loom));
    assert!(w.game.open_block(&w.loader, SPOT));
    for (cell, (name, count)) in laid.iter().enumerate() {
        let laid = stack(&w, name, *count);
        put(&mut w, 9, laid);
        click(&mut w, SlotRef::player(9), Click::Primary);
        click(&mut w, SlotRef::craft(cell), Click::Primary);
    }
    w
}

#[test]
fn the_loom_dyes_a_piece_without_calling_it_a_banner() {
    let mut w = at_loom(&[
        ("strata:iron_plate_helmet", 1),
        ("strata:red_dye", 1),
        ("strata:blue_dye", 1),
    ]);
    all_but(&mut w, &[FIRST_BANNER, DYED_GEAR]);
    let result = w.game.crafting_view().unwrap().result.unwrap();
    assert_eq!(
        DyeMix::read_from(&result.data),
        mix(&["strata:red", "strata:blue"])
    );
    // No pattern goes on a helmet.
    request(&mut w, InventoryRequest::ChooseCut(0));
    assert_eq!(w.game.crafting_view().unwrap().chosen, None);
    click(&mut w, RESULT, Click::Primary);
    assert_eq!(w.game.inventory().cursor, Some(result));
    assert!(w.game.crafting_view().unwrap().grid.is_empty());
    assert!(!made(&w, FIRST_BANNER), "only a banner makes it");
    assert!(made(&w, DYED_GEAR));
}

#[test]
fn an_upgrade_and_a_repair_keep_the_colour() {
    let w = world();
    let mut helmet = dyed(&w, "strata:iron_plate_helmet", &["strata:red"]);
    let cloth = stack(&w, "strata:cloth", 4);
    let mut upgraded = at_anvil(helmet.clone(), Some(cloth));
    let lightening = upgrade_index(&upgraded, "strata:lightening");
    request(
        &mut upgraded,
        InventoryRequest::ChooseUpgrade(Some(lightening)),
    );
    helmet.durability = Some(3);
    let ingots = stack(&w, "strata:iron_ingot", 2);
    let repaired = at_anvil(helmet, Some(ingots));
    for (w, what) in [(upgraded, "upgrade"), (repaired, "repair")] {
        let result = w.game.crafting_view().unwrap().result;
        let result = result.unwrap_or_else(|| panic!("{what}"));
        assert_eq!(DyeMix::read_from(&result.data), mix(&["strata:red"]));
    }
}

#[test]
fn thrown_and_stored_a_piece_keeps_its_own_colour() {
    let mut w = world();
    w.game.set_mode(GameMode::Survival);
    let (red, blue) = (
        dyed(&w, "strata:leather_cap", &["strata:red"]),
        dyed(&w, "strata:leather_cap", &["strata:blue"]),
    );
    let at = w.game.player_body().unwrap().position;
    w.game.spill([red.clone(), blue.clone()], at);
    let fallen: Vec<_> = (w.game.ecs.drops.iter())
        .map(|(_, drop)| drop.stack.clone())
        .collect();
    assert!(fallen.contains(&red) && fallen.contains(&blue));
    put(&mut w, 9, red.clone());
    put(&mut w, 10, blue.clone());
    click(&mut w, SlotRef::player(9), Click::Primary);
    click(&mut w, SlotRef::player(10), Click::Primary);
    let inventory = w.game.inventory();
    assert_eq!(inventory.cursor, Some(blue), "exchanged, not merged");
    assert_eq!(inventory.slots.slots[10], Some(red));
}

#[test]
fn a_creative_client_cannot_forge_a_colour() {
    let mut w = world();
    w.game.set_mode(GameMode::Creative);
    let mut set = |stack: ItemStack| {
        let asked = Some(stack.clone());
        request(
            &mut w,
            InventoryRequest::CreativeSet {
                index: 9,
                stack: asked,
            },
        );
        let taken = w.game.inventory().slots.slots[9] == Some(stack);
        w.game.with_inventory(|i, _| i.slots.slots[9] = None);
        taken
    };
    let w = world();
    assert!(set(dyed(&w, "strata:leather_cap", &["strata:red"])));
    assert!(!set(dyed(&w, "strata:leather_cap", &["strata:nope"])));
    assert!(!set(dyed(&w, "strata:iron_pickaxe", &["strata:red"])));
    let mut forged = dyed(&w, "strata:leather_cap", &[]);
    (forged.data).set("strata:dye".parse().unwrap(), DataValue::Int(3));
    assert!(!set(forged));
}

#[test]
fn washing_is_free_and_is_no_dyeing() {
    let w = world();
    let cap = dyed(&w, "strata:leather_cap", &["strata:red"]);
    let mut w = at_loom(&[]);
    all_but(&mut w, &[DYED_GEAR]);
    put(&mut w, 9, cap);
    click(&mut w, SlotRef::player(9), Click::Primary);
    click(&mut w, SlotRef::craft(0), Click::Primary);
    click(&mut w, RESULT, Click::Primary);
    let plain = stack(&w, "strata:leather_cap", 1);
    assert_eq!(w.game.inventory().cursor, Some(plain));
    assert!(!made(&w, DYED_GEAR));
}

/// At a forge, choosing the crampon boots lays the ingredients the player has.
fn crampons_from(boots: &[ItemStack]) -> (World, ItemStack) {
    let mut w = world();
    w.game.set_mode(GameMode::Survival);
    let forge = block(&w.content, "strata:forge");
    assert!(w.loader.set_block(SPOT, forge));
    assert!(w.game.open_block(&w.loader, SPOT));
    let others = [
        stack(&w, "strata:iron_ingot", 2),
        stack(&w, "strata:coal", 1),
    ];
    for (index, stack) in boots.iter().chain(&others).enumerate() {
        put(&mut w, 9 + index, stack.clone());
    }
    let recipes = w.content.benches.list().iter();
    let index = (recipes.map(|recipe| recipe.id.to_string()))
        .position(|id| id == "strata:crampon_boots")
        .unwrap();
    request(&mut w, InventoryRequest::ChooseCut(index as u16));
    let result = w.game.crafting_view().unwrap().result.unwrap();
    (w, result)
}

#[test]
fn boots_made_from_dyed_ones_keep_the_colour_but_plain_ones_go_first() {
    let w = world();
    let red = dyed(&w, "strata:leather_boots", &["strata:red"]);
    let plain = stack(&w, "strata:leather_boots", 1);
    let (_, result) = crampons_from(std::slice::from_ref(&red));
    assert_eq!(DyeMix::read_from(&result.data), mix(&["strata:red"]));
    let (w, result) = crampons_from(&[red.clone(), plain]);
    assert!(result.data.is_empty());
    assert!(w.game.inventory().slots.slots.contains(&Some(red)));
}

#[test]
fn a_creative_client_cannot_hide_a_false_dye_in_a_bag() {
    use strata_core::bag::BagContents;
    let mut w = world();
    let mut set = |inner: ItemStack| {
        let mut bag = stack(&w, "strata:leather_backpack", 1);
        let layout = w.content.bags.get(bag.item).unwrap().layout.clone();
        let mut contents = BagContents::read(&bag.data, &layout).0;
        contents.storage.slots[0] = Some(inner);
        contents.write(&mut bag.data);
        request(
            &mut w,
            InventoryRequest::CreativeSet {
                index: 9,
                stack: Some(bag.clone()),
            },
        );
        let taken = w.game.inventory().slots.slots[9] == Some(bag);
        w.game.with_inventory(|i, _| i.slots.slots[9] = None);
        taken
    };
    let w = world();
    assert!(set(dyed(&w, "strata:leather_cap", &["strata:red"])));
    assert!(!set(dyed(&w, "strata:leather_cap", &["strata:nope"])));
    assert!(!set(dyed(&w, "strata:stone", &["strata:red"])));
}
