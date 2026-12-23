//! Banners keep their patterns from the hand to the wall and back, and the banner loom
//! obeys nobody but the rules.

use super::tests::{World, block, hold, mine_side, wait, world};
use super::*;
use crate::save::SavedData;
use strata_core::banner::{BannerLayer, BannerLayers};
use strata_core::content::Face;
use strata_core::inventory::{Area, Click, ItemStack, SlotRef};
use strata_core::raycast::RayHit;
use strata_protocol::{BlockDisplay, InventoryRequest};

const GROUND: BlockPos = BlockPos { x: 11, y: 63, z: 8 };
const BANNER: BlockPos = BlockPos { x: 11, y: 64, z: 8 };
const RESULT: SlotRef = SlotRef {
    area: Area::CraftResult,
    index: 0,
};
const LOOM: BlockPos = BlockPos::new(10, 64, 8);

fn item(w: &World, name: &str) -> ItemId {
    w.content.items.key(&name.parse().unwrap()).unwrap()
}

fn layers(list: &[(&str, &str)]) -> BannerLayers {
    let id = |name: &str| format!("strata:{name}").parse().unwrap();
    let layer = |&(pattern, dye): &(&str, &str)| BannerLayer {
        pattern: id(pattern),
        dye: id(dye),
    };
    BannerLayers(list.iter().map(layer).collect())
}

fn pretty() -> BannerLayers {
    layers(&[("cross", "white"), ("paw", "blue")])
}

fn stack_with(w: &World, layers: &BannerLayers) -> ItemStack {
    let mut stack = ItemStack::new(item(w, "strata:red_banner"), 1, &w.game.rules);
    layers.write_to(&mut stack.data);
    stack
}

/// A red banner with `pretty` patterns stood on the ground, in survival.
fn with_banner() -> World {
    let mut w = world();
    w.game.set_mode(GameMode::Survival);
    wait(&mut w, 3);
    let stack = stack_with(&w, &pretty());
    w.game
        .with_inventory(|inventory, _| *inventory.selected_slot_mut() = Some(stack));
    let banner = block(&w.content, "strata:red_banner");
    w.game.take_messages();
    let hit = RayHit::middle(GROUND, Face::Up);
    assert_eq!(w.game.place_block(&mut w.loader, hit, banner).len(), 1);
    assert_eq!(w.game.held_item(), None, "used up");
    w
}

fn dropped(w: &World) -> Vec<(ItemId, u16, BannerLayers)> {
    (w.game.ecs.drops.iter())
        .map(|(_, drop)| {
            let layers = BannerLayers::read_from(&drop.stack.data);
            (drop.stack.item, drop.stack.count, layers)
        })
        .collect()
}

#[test]
fn a_banner_hung_shows_its_patterns() {
    let mut w = with_banner();
    let shown = ServerMessage::BlockShows {
        pos: BANNER,
        display: Some(BlockDisplay::Banner(pretty())),
    };
    assert!(w.game.take_messages().contains(&shown));
    let column = w.game.column_displays(&w.loader, BANNER.column());
    assert_eq!(column, [shown]);
}

#[test]
fn mined_or_fallen_it_gives_back_one_banner_with_its_patterns() {
    let mined = |w: &mut World| {
        hold(w, None);
        wait(w, 3);
        assert!(!mine_side(w, BANNER, Face::Up).is_empty());
    };
    let floor_gone = |w: &mut World| {
        w.game
            .set_block(&mut w.loader, GROUND, BlockId::AIR, &mut Vec::new());
    };
    for take_down in [&mined as &dyn Fn(&mut World), &floor_gone] {
        let mut w = with_banner();
        take_down(&mut w);
        assert_eq!(w.loader.block(BANNER), Some(BlockId::AIR));
        let red = item(&w, "strata:red_banner");
        assert_eq!(dropped(&w), [(red, 1, pretty())]);
        assert!(w.game.block_entities.get(&BANNER).is_none());
        assert!(w.game.torn.is_empty());
    }
}

/// Two banners of one colour falling together each keep something, and none is made up.
#[test]
fn plain_and_decorated_banners_do_not_mix() {
    let mut w = with_banner();
    let banner = block(&w.content, "strata:red_banner");
    let beside = BANNER.neighbour(Face::East);
    w.game
        .set_block(&mut w.loader, beside, banner, &mut Vec::new());
    let floor = [GROUND, GROUND.neighbour(Face::East)].map(|pos| (pos, BlockId::AIR));
    w.game.set_blocks(&mut w.loader, &floor, &mut Vec::new());
    let mut found: Vec<_> = dropped(&w).into_iter().map(|(_, n, l)| (n, l)).collect();
    found.sort_by_key(|(_, layers)| layers.0.len());
    assert_eq!(found, [(1, BannerLayers::default()), (1, pretty())]);
}

#[test]
fn patterns_survive_the_save() {
    let w = with_banner();
    let items = &w.content.items;
    let data = &w.game.block_entities.get(&BANNER).unwrap().data;
    let text = ron::to_string(&SavedData::from_data(data, items)).unwrap();
    let back: SavedData = ron::from_str(&text).unwrap();
    assert_eq!(BannerLayers::read_from(&back.to_data(items)), pretty());
}

fn request(w: &mut World, request: InventoryRequest) {
    w.game
        .inventory_request(&w.loader, request, &|item, _| item.0.to_string());
}

fn click(w: &mut World, slot: SlotRef) {
    let click = Click::Primary;
    request(w, InventoryRequest::Click { slot, click });
}

/// At a loom, a red banner and a blue dye laid.
fn at_loom() -> World {
    let mut w = world();
    w.game.set_mode(GameMode::Survival);
    let loom = block(&w.content, "strata:banner_loom");
    assert!(w.loader.set_block(LOOM, loom));
    wait(&mut w, 3);
    assert!(w.game.open_block(&w.loader, LOOM));
    for (cell, name) in [(0, "strata:red_banner"), (1, "strata:blue_dye")] {
        let stack = ItemStack::new(item(&w, name), 1, &w.game.rules);
        w.game
            .with_inventory(|inventory, _| inventory.cursor = Some(stack));
        click(&mut w, SlotRef::craft(cell));
    }
    w
}

#[test]
fn the_loom_adds_the_chosen_pattern_and_uses_the_dye() {
    let mut w = at_loom();
    let view = w.game.crafting_view().unwrap();
    assert_eq!(view.cuts.len(), w.game.rules.banners.patterns().len());
    assert!(view.result.is_none(), "nothing chosen yet");
    request(&mut w, InventoryRequest::ChooseCut(2));
    let made = w.game.crafting_view().unwrap().result.unwrap();
    click(&mut w, RESULT);
    let cursor = w
        .game
        .with_inventory(|inventory, _| inventory.cursor.clone());
    assert_eq!(cursor.flatten(), Some(made.clone()));
    assert_eq!(BannerLayers::read_from(&made.data).0.len(), 1);
    let view = w.game.crafting_view().unwrap();
    assert!(view.grid.is_empty() && view.result.is_none());
}

#[test]
fn the_loom_refuses_unknown_patterns_and_distant_or_missing_looms() {
    let mut w = at_loom();
    for choice in [u16::MAX, 200] {
        request(&mut w, InventoryRequest::ChooseCut(choice));
        assert_eq!(w.game.crafting_view().unwrap().chosen, None);
    }
    click(&mut w, RESULT);
    assert!(!w.game.crafting_view().unwrap().grid.is_empty());

    w.game
        .set_block(&mut w.loader, LOOM, BlockId::AIR, &mut Vec::new());
    request(&mut w, InventoryRequest::ChooseCut(0));
    let view = w.game.crafting_view().unwrap();
    assert!(view.station.is_none() && view.chosen.is_none());

    let mut w = world();
    request(&mut w, InventoryRequest::ChooseCut(0));
    assert_eq!(w.game.crafting_view().unwrap().chosen, None, "no loom open");
}

#[test]
fn a_loom_out_of_reach_or_a_spectator_gets_nothing() {
    let far = |w: &mut World| {
        let body = w.game.ecs.bodies.get_mut(w.game.player).unwrap();
        body.position.x += 40.0;
    };
    let spectator = |w: &mut World| {
        w.game.set_mode(GameMode::Spectator);
    };
    for leave in [&far as &dyn Fn(&mut World), &spectator] {
        let mut w = at_loom();
        leave(&mut w);
        request(&mut w, InventoryRequest::ChooseCut(0));
        click(&mut w, RESULT);
        let cursor = w
            .game
            .with_inventory(|inventory, _| inventory.cursor.clone());
        assert_eq!(cursor.flatten(), None);
        let view = w.game.crafting_view();
        assert!(view.is_none_or(|view| view.result.is_none()));
    }
}

fn click_as(w: &mut World, slot: SlotRef, click: Click) {
    request(w, InventoryRequest::Click { slot, click });
}

#[test]
fn a_chest_keeps_the_patterns_even_broken() {
    let mut w = world();
    w.game.set_mode(GameMode::Survival);
    assert!(w.loader.set_block(LOOM, block(&w.content, "strata:chest")));
    let stack = stack_with(&w, &pretty());
    w.game
        .with_inventory(|inventory, _| *inventory.selected_slot_mut() = Some(stack.clone()));
    wait(&mut w, 3);
    assert!(w.game.open_block(&w.loader, LOOM));
    let hand = w.game.inventory().selected_index();
    click_as(&mut w, SlotRef::player(hand), Click::Transfer);
    assert_eq!(w.game.held_item(), None);
    w.game.close_container();
    let kept = &w.game.block_entities.get(&LOOM).unwrap().container;
    assert!(kept.slots.contains(&Some(stack)));
    assert!(!mine_side(&mut w, LOOM, Face::Up).is_empty());
    let red = item(&w, "strata:red_banner");
    assert!(dropped(&w).contains(&(red, 1, pretty())));
}

/// Two banners on the 3×3 floor a hammer takes away, each with its own patterns.
#[test]
fn an_area_hammer_under_banners_gives_each_back() {
    let mut w = with_banner();
    let other = layers(&[("star", "pink")]);
    let beside = GROUND.neighbour(Face::South);
    let stack = stack_with(&w, &other);
    w.game
        .with_inventory(|inventory, _| *inventory.selected_slot_mut() = Some(stack));
    wait(&mut w, 3);
    let banner = block(&w.content, "strata:red_banner");
    let hit = RayHit::middle(beside, Face::Up);
    assert_eq!(w.game.place_block(&mut w.loader, hit, banner).len(), 1);
    let hammer = ItemStack::new(item(&w, "strata:iron_hammer"), 1, &w.game.rules);
    let area = "strata:hammer_area".parse().unwrap();
    let hammer = strata_core::upgrade::with_upgrade(&hammer, &area, 3);
    w.game
        .with_inventory(|inventory, _| *inventory.selected_slot_mut() = Some(hammer));
    wait(&mut w, 3);
    mine_side(&mut w, GROUND.neighbour(Face::West), Face::Up);
    let red = item(&w, "strata:red_banner");
    let mut found = dropped(&w);
    found.retain(|(item, ..)| *item == red);
    found.sort_by_key(|(.., layers)| layers.0.len());
    assert_eq!(found, [(red, 1, other), (red, 1, pretty())]);
}
