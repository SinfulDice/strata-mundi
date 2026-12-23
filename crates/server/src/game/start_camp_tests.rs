#![allow(clippy::unwrap_used)]

use super::storage_tests::{item, put, request, survival};
use super::tests::{World, block, wait};
use super::vitals_tests::{id, place_body, put_block};
use super::*;
use strata_core::content::Face;
use strata_core::dimension::DimensionId;
use strata_core::inventory::ItemRules;
use strata_core::messages::{note_mark, note_message};
use strata_core::raycast::RayHit;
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
        tent: Some(TENT),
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
    for page in ["survival", "camping", "orientation", "utilities", "writing"] {
        assert_eq!(count(&format!("strata:recipe_page_{page}")), 1, "{page}");
    }
    let note = stacks
        .iter()
        .find(|s| s.item == item(&w, "strata:leaf_note"))
        .unwrap();
    assert_eq!(note_message(&note.data), Some(id("strata:camp_note")));
    let moon = stacks
        .iter()
        .find(|s| s.item == item(&w, "strata:moon_note"));
    let message = moon.and_then(|note| note_message(&note.data));
    assert_eq!(message, Some(id("strata:camp_moon_note")));
    let map = stacks
        .iter()
        .find(|s| s.item == item(&w, "strata:scribbled_map"))
        .unwrap();
    let mark = note_mark(&map.data).unwrap();
    assert_eq!(mark.pos, [HINT.x, HINT.y, HINT.z]);
    assert_eq!(
        mark.dimension,
        Some(id("strata:terra")),
        "the map knows its dimension"
    );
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
    w.game.place_block(
        &mut w.loader,
        RayHit::middle(BlockPos::new(8, 63, 6), Face::Up),
        bed,
    );
    wait(&mut w, 2);
    w.game.set_daylight(1.0);
    let foot = BlockPos::new(8, 64, 6);
    w.game.use_block(&mut w.loader, foot, [8; 3]);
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

#[test]
fn without_a_chest_the_supplies_go_into_the_bag_in_full_stacks() {
    let mut w = survival();
    let mut camp = w.content.camp.clone().unwrap();
    let (torch, pickaxe) = (item(&w, "strata:torch"), item(&w, "strata:wooden_pickaxe"));
    camp.supplies = vec![(torch, 150), (pickaxe, 3)];
    w.game.stock_camp(&camp, None, Some(HINT));
    let stacks: Vec<_> = w
        .game
        .inventory()
        .slots
        .slots
        .into_iter()
        .flatten()
        .collect();
    let most = w.game.rules.max_stack(torch);
    let torches: Vec<u16> = (stacks.iter())
        .filter(|s| s.item == torch)
        .map(|s| s.count)
        .collect();
    assert_eq!(torches.iter().sum::<u16>(), 150);
    assert!(torches.iter().all(|&count| count <= most), "{torches:?}");
    assert_eq!(stacks.iter().filter(|s| s.item == pickaxe).count(), 3);
    let map = item(&w, "strata:scribbled_map");
    assert!(stacks.iter().any(|s| s.item == map));
    assert_eq!(w.game.journal().len(), camp.journal.len());
}

/// A camp in column (1, 0), not loaded; `tent` says whether its tent stands there.
fn far_camp_column(w: &mut World, tent: bool) {
    let stone = block(&w.content, "strata:stone");
    let mut column =
        strata_core::chunk::Column::empty(strata_core::coords::ColumnPos { x: 1, z: 0 });
    for (x, y, z) in
        (0..16).flat_map(|x| (0..64).flat_map(move |y| (0..16).map(move |z| (x, y, z))))
    {
        column.set(x, y, z, stone);
    }
    if tent {
        column.set(4, 64, 4, block(&w.content, "strata:tent"));
    }
    w.loader.insert(column);
}

#[test]
fn a_camp_out_of_the_loaded_world_is_checked_once_its_tent_arrives() {
    for standing in [true, false] {
        let mut w = camp_world();
        let (tent, wake) = (BlockPos::new(20, 64, 4), BlockPos::new(20, 64, 6));
        w.game.set_camp(Some(CampSite {
            dimension: id("strata:terra"),
            tent: Some(tent),
            wake,
        }));
        let back = die_and_respawn(&mut w);
        assert!(back.distance(DVec3::new(20.5, 64.0, 6.5)) < 0.01, "{back}");
        far_camp_column(&mut w, standing);
        w.game.tick(&mut w.loader);
        let at = w.game.player_body().unwrap().position;
        if standing {
            assert!(w.game.camp().is_some());
            assert!(at.distance(DVec3::new(20.5, 64.0, 6.5)) < 0.5, "{at}");
        } else {
            assert!(w.game.camp().is_none(), "a tent gone is forgotten");
            assert!(at.distance(DVec3::new(12.5, 64.0, 12.5)) < 0.5, "{at}");
        }
    }
}

#[test]
fn a_camp_without_a_tent_is_no_way_back() {
    let mut w = camp_world();
    w.game.set_camp(Some(CampSite {
        dimension: id("strata:terra"),
        tent: None,
        wake: WAKE,
    }));
    let back = die_and_respawn(&mut w);
    assert!(back.distance(DVec3::new(12.5, 64.0, 12.5)) < 0.01, "{back}");
}

#[test]
fn a_map_read_in_another_dimension_marks_the_place_in_its_own() {
    let mut w = camp_world();
    let map = chest_items(&w)
        .into_iter()
        .find(|s| s.item == item(&w, "strata:scribbled_map"));
    w.game
        .set_world_seed(1, &DimensionId(id("strata:elsewhere")));
    w.game
        .with_inventory(|inventory, _| inventory.slots.slots[0] = map);
    request(&mut w, InventoryRequest::ReadNote { slot: 0 });
    let marks = w.game.saved_marks();
    assert_eq!(marks.len(), 1);
    assert_eq!(marks[0].dimension, id("strata:terra"));
    let kinds: Vec<String> = (w.game.landmarks().iter())
        .map(|l| l.kind.to_string())
        .collect();
    assert!(!kinds.contains(&"strata:marked".to_owned()), "{kinds:?}");
}

fn told_journal(w: &mut World) -> Vec<strata_core::id::Identifier> {
    (w.game.take_messages().into_iter())
        .filter_map(|message| match message {
            ServerMessage::Journal { lines, .. } => Some(lines),
            _ => None,
        })
        .next_back()
        .unwrap()
}

#[test]
fn every_note_is_known_when_the_history_is_not_to_discover() {
    use strata_core::discovery::Discovery;
    let mut w = survival();
    w.game.write_journal(&[id("strata:camp_note")]);
    assert_eq!(told_journal(&mut w), [id("strata:camp_note")]);
    w.game.set_discovery(Discovery {
        lore: false,
        ..Discovery::default()
    });
    let all = told_journal(&mut w);
    assert_eq!(all.len(), w.content.messages.messages.len());
    assert_eq!(all[0], id("strata:camp_note"), "those read come first");
    assert_eq!(w.game.journal(), [id("strata:camp_note")], "saved as read");
    w.game.set_discovery(Discovery::default());
    assert_eq!(told_journal(&mut w).len(), 1);
    w.game.set_mode(GameMode::Creative);
    assert_eq!(told_journal(&mut w).len(), all.len(), "creative knows all");
}
