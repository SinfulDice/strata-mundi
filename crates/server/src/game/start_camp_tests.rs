#![allow(clippy::unwrap_used)]

use super::storage_tests::{item, put, request, survival};
use super::tests::{World, block, wait};
use super::vitals_tests::{id, place_body, put_block};
use super::*;
use strata_core::content::Face;
use strata_core::dimension::DimensionId;
use strata_core::messages::{note_mark, note_message};
use strata_core::survival::engine;
use strata_protocol::InventoryRequest;

const TENT: BlockPos = BlockPos::new(4, 64, 4);
const WAKE: BlockPos = BlockPos::new(4, 64, 6);
const CHEST: BlockPos = BlockPos::new(6, 64, 4);
const HINT: BlockPos = BlockPos::new(300, 70, -200);

fn camp_world() -> World {
    let mut w = survival();
    w.game.set_world_seed(1, &DimensionId(id("strata:terra")));
    w.game.set_spawn(DVec3::new(12.5, 64.0, 12.5));
    put_block(&mut w, TENT, "strata:tent");
    put_block(&mut w, CHEST, "strata:chest");
    w.game.set_camp(Some(CampSite {
        dimension: id("strata:terra"),
        tent: TENT,
        wake: WAKE,
    }));
    let camp = w.content.camp.clone().unwrap();
    w.game.stock_camp(&camp, Some(CHEST), Some(HINT));
    w
}

fn die_and_respawn(w: &mut World) -> DVec3 {
    w.game.hurt(w.game.player, &engine("fall"), 1000.0);
    w.game.tick(&mut w.loader);
    assert!(w.game.respawn(&w.loader));
    w.game.player_body().unwrap().position
}

fn chest_items(w: &World) -> Vec<strata_core::inventory::ItemStack> {
    w.game.block_entities[&CHEST]
        .container
        .slots
        .iter()
        .flatten()
        .cloned()
        .collect()
}

#[test]
fn the_camp_chest_holds_food_a_tool_light_pages_a_note_and_a_map() {
    let w = camp_world();
    let stacks = chest_items(&w);
    let count = |name: &str| -> u16 {
        let wanted = item(&w, name);
        stacks
            .iter()
            .filter(|s| s.item == wanted)
            .map(|s| s.count)
            .sum()
    };
    assert_eq!(count("strata:bread"), 4);
    assert_eq!(count("strata:wooden_pickaxe"), 1);
    assert_eq!(count("strata:torch"), 8);
    assert_eq!(count("strata:recipe_page_survival"), 1);
    let note = stacks
        .iter()
        .find(|s| s.item == item(&w, "strata:leaf_note"))
        .unwrap();
    assert_eq!(note_message(&note.data), Some(id("strata:camp_note")));
    let map = stacks
        .iter()
        .find(|s| s.item == item(&w, "strata:scribbled_map"))
        .unwrap();
    assert_eq!(note_mark(&map.data), Some([HINT.x, HINT.y, HINT.z]));
    let journal = w.game.journal();
    assert_eq!(
        journal,
        [id("strata:camp_arrival"), id("strata:camp_dream")]
    );
}

#[test]
fn without_a_bed_the_player_comes_back_to_the_camp_tent_then_to_their_bed() {
    let mut w = camp_world();
    w.game.take_messages();
    let back = die_and_respawn(&mut w);
    assert!(back.distance(DVec3::new(4.5, 64.0, 6.5)) < 0.01, "{back}");
    place_body(&mut w, DVec3::new(8.5, 64.0, 8.5));
    w.game.set_look([0.0, 0.0]);
    put(&mut w, 0, "strata:red_bed", 1);
    let bed = block(&w.content, "strata:red_bed");
    w.game
        .place_block(&mut w.loader, BlockPos::new(8, 63, 6), Face::Up, bed);
    wait(&mut w, 2);
    w.game.set_daylight(1.0);
    let foot = BlockPos::new(8, 64, 6);
    w.game.use_block(&mut w.loader, foot);
    assert!(w.game.bed().is_some());
    let back = die_and_respawn(&mut w);
    assert!(
        back.distance(DVec3::new(4.5, 64.0, 6.5)) > 1.0,
        "at the bed: {back}"
    );
    assert!(back.distance(DVec3::new(8.5, 64.0, 6.5)) <= 1.0, "{back}");
}

#[test]
fn a_camp_without_its_tent_sends_the_player_to_the_spawn_point() {
    let mut w = camp_world();
    put_block(&mut w, TENT, "strata:air");
    let back = die_and_respawn(&mut w);
    assert!(back.distance(DVec3::new(12.5, 64.0, 12.5)) < 0.01, "{back}");
    assert!(w.game.camp().is_none());
}

#[test]
fn a_note_read_goes_into_the_journal_and_a_map_marks_its_place() {
    let mut w = camp_world();
    let stacks = chest_items(&w);
    let note = stacks
        .iter()
        .find(|s| s.item == item(&w, "strata:leaf_note"))
        .cloned();
    w.game
        .with_inventory(|inventory, _| inventory.slots.slots[0] = note);
    w.game.take_messages();
    request(&mut w, InventoryRequest::ReadNote { slot: 0 });
    let journal = w.game.journal().to_vec();
    assert_eq!(journal.last(), Some(&id("strata:camp_note")));
    let opened = w.game.take_messages().into_iter().find_map(|m| match m {
        ServerMessage::Journal { open, .. } => open,
        _ => None,
    });
    assert_eq!(opened, Some(id("strata:camp_note")));
    assert!(
        w.game.inventory().slots.slots[0].is_some(),
        "the note is kept"
    );
    let map = stacks
        .iter()
        .find(|s| s.item == item(&w, "strata:scribbled_map"))
        .cloned();
    w.game
        .with_inventory(|inventory, _| inventory.slots.slots[0] = map);
    request(&mut w, InventoryRequest::ReadNote { slot: 0 });
    let kinds: Vec<String> = w
        .game
        .landmarks()
        .iter()
        .map(|l| l.kind.to_string())
        .collect();
    assert!(kinds.contains(&"strata:marked".to_owned()), "{kinds:?}");
    assert!(kinds.contains(&"strata:camp".to_owned()), "{kinds:?}");
    request(&mut w, InventoryRequest::ReadNote { slot: 0 });
    assert_eq!(
        w.game.journal().len(),
        journal.len() + 1,
        "read twice, written once"
    );
}

#[test]
fn a_blank_note_is_not_read() {
    let mut w = survival();
    put(&mut w, 0, "strata:moon_note", 1);
    request(&mut w, InventoryRequest::ReadNote { slot: 0 });
    assert!(w.game.journal().is_empty());
}
