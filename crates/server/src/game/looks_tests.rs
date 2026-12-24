#![allow(clippy::unwrap_used)]

use super::bag_tests::slot;
use super::death_tests::kill;
use super::inventory_tests::request;
use super::storage_tests::{click, item, put, survival};
use super::tests::World;
use super::*;
use strata_core::content::EquipSlot;
use strata_core::inventory::{ARMOR, Click, DataValue, HOTBAR, LOOKS, MAIN, SlotRef};
use strata_core::survival::{DeathItems, engine};
use strata_protocol::InventoryRequest;

const PLATE: &str = "strata:diamond_plate_helmet";
const CAP: &str = "strata:leather_cap";
const HEAD: usize = LOOKS.start;

/// The name of what shows for a piece.
fn seen(w: &World, piece: EquipSlot) -> Option<String> {
    let inventory = w.game.inventory();
    let place = EquipSlot::SEEN.iter().position(|p| *p == piece)?;
    let item = inventory.seen()[place]?.item;
    Some(w.content.items.identifier(item)?.to_string())
}

fn hide(w: &mut World, piece: EquipSlot, hidden: bool) {
    request(w, InventoryRequest::HidePiece { piece, hidden });
}

/// Leather worn, with plates and a cloak to be seen.
fn disguised() -> World {
    let mut w = survival();
    put(&mut w, ARMOR.start, CAP, 1);
    put(&mut w, HEAD, PLATE, 1);
    put(&mut w, LOOKS.end - 1, "strata:wool_cloak", 1);
    w
}

#[test]
fn a_look_shows_and_changes_no_statistic() {
    let mut w = survival();
    put(&mut w, ARMOR.start, CAP, 1);
    let bare = w.game.equipment();
    let speed = w.game.movement_speed(w.game.player);
    for (slot, name) in LOOKS.zip([
        PLATE,
        "strata:diamond_plate_chestplate",
        "strata:diamond_plate_leggings",
        "strata:leaping_boots",
        "strata:wool_cloak",
    ]) {
        put(&mut w, slot, name, 1);
    }
    let dressed = w.game.equipment();
    assert_eq!(
        dressed.stats, bare.stats,
        "neither protection nor set bonus"
    );
    assert_eq!(dressed.mobility, bare.mobility);
    assert_eq!(w.game.movement_speed(w.game.player), speed);
    assert!(!w.game.worn_items().contains(&item(&w, PLATE)));
    assert_eq!(seen(&w, EquipSlot::Head).unwrap(), PLATE);
    assert_eq!(seen(&w, EquipSlot::Cloak).unwrap(), "strata:wool_cloak");
}

#[test]
fn blows_wear_the_armour_and_not_the_look() {
    let mut w = disguised();
    let look = slot(&w, HEAD);
    let worn = slot(&w, ARMOR.start).unwrap().durability;
    w.game.hurt(w.game.player, &engine("physical"), 6.0);
    w.game.wear_armor(6.0);
    assert!(slot(&w, ARMOR.start).unwrap().durability < worn);
    assert_eq!(slot(&w, HEAD), look);
}

#[test]
fn pieces_are_hidden_and_shown_again() {
    let mut w = disguised();
    hide(&mut w, EquipSlot::Head, true);
    hide(&mut w, EquipSlot::Head, true);
    hide(&mut w, EquipSlot::Ring, true);
    assert_eq!(
        w.game.inventory().hidden,
        [EquipSlot::Head],
        "rings never show"
    );
    assert_eq!(seen(&w, EquipSlot::Head), None);
    hide(&mut w, EquipSlot::Head, false);
    assert_eq!(seen(&w, EquipSlot::Head).unwrap(), PLATE);
    w.game.with_inventory(|i, _| i.slots.slots[HEAD] = None);
    assert_eq!(seen(&w, EquipSlot::Head).unwrap(), CAP);
}

#[test]
fn look_slots_exchange_their_own_pieces_and_refuse_the_others() {
    let mut w = disguised();
    put(&mut w, 0, CAP, 1);
    put(&mut w, 1, "strata:stone", 5);
    put(&mut w, 2, "strata:leather_backpack", 1);
    click(&mut w, SlotRef::player(0), Click::Primary);
    click(&mut w, SlotRef::player(HEAD), Click::Primary);
    assert_eq!(slot(&w, HEAD).unwrap().item, item(&w, CAP));
    assert_eq!(w.game.inventory().cursor.unwrap().item, item(&w, PLATE));
    click(&mut w, SlotRef::player(HEAD + 1), Click::Primary);
    assert!(slot(&w, HEAD + 1).is_none(), "a helmet is no chest piece");
    click(&mut w, SlotRef::player(0), Click::Primary);
    for quick in [1, 2] {
        for look in LOOKS {
            click(&mut w, SlotRef::player(look), Click::HotbarSwap(quick));
        }
        assert!(slot(&w, usize::from(quick)).is_some());
    }
    assert_eq!(slot(&w, 1).unwrap().count, 5);
    // A shift click takes it off, never to the worn slot.
    w.game
        .with_inventory(|i, _| i.slots.slots[ARMOR.start] = None);
    click(&mut w, SlotRef::player(HEAD), Click::Transfer);
    assert!(slot(&w, HEAD).is_none() && slot(&w, ARMOR.start).is_none());
    assert_eq!(slot(&w, MAIN.start).unwrap().item, item(&w, CAP));
    let past = SlotRef::player(LOOKS.end);
    click(&mut w, past, Click::HotbarSwap(1));
    assert_eq!(slot(&w, 1).unwrap().count, 5, "no such slot");
}

#[test]
fn a_look_follows_the_rule_of_the_world_at_death() {
    let whole = |w: &World| {
        let held = w.game.inventory();
        let held = held.slots.slots.into_iter().flatten().map(|s| s.item);
        let fallen = w.game.ecs.drops.iter().map(|(_, drop)| drop.stack.item);
        let buried = w.game.block_entities.iter();
        let buried = buried.flat_map(|(_, e)| e.container.slots.iter().flatten().map(|s| s.item));
        let mut all: Vec<_> = held.chain(fallen).chain(buried).collect();
        all.sort();
        all
    };
    for mode in [DeathItems::Keep, DeathItems::Drop, DeathItems::Tomb] {
        let mut w = disguised();
        w.game.set_death_items(mode);
        // The blow would break it.
        w.game
            .with_inventory(|i, _| i.slots.slots[ARMOR.start] = None);
        let before = (whole(&w), slot(&w, HEAD));
        kill(&mut w);
        assert_eq!(whole(&w), before.0, "{mode:?}");
        let kept = mode == DeathItems::Keep;
        assert_eq!(slot(&w, HEAD).is_some(), kept, "{mode:?}");
        if mode == DeathItems::Tomb {
            w.game.respawn(&w.loader);
            w.game
                .use_block(&mut w.loader, BlockPos::new(8, 64, 8), [8; 3]);
            assert_eq!(slot(&w, HEAD), before.1, "back where it was");
        }
    }
}

/// Older gravestones hold loose stacks where the look slots are now.
#[test]
fn a_gravestone_from_before_puts_nothing_in_the_look_slots() {
    let mut w = survival();
    w.game.set_death_items(DeathItems::Tomb);
    put(&mut w, 0, "strata:stone", 5);
    kill(&mut w);
    let pos = BlockPos::new(8, 64, 8);
    let cap = strata_core::inventory::ItemStack::new(item(&w, CAP), 1, &w.game.rules);
    let entity = w.game.block_entities.get_mut(&pos).unwrap();
    assert!(matches!(
        entity.data.0.remove(&engine("slots")),
        Some(DataValue::Int(52))
    ));
    entity.container.slots.truncate(LOOKS.start);
    entity.container.slots.push(Some(cap.clone()));
    w.game.respawn(&w.loader);
    w.game.use_block(&mut w.loader, pos, [8; 3]);
    assert!(slot(&w, HEAD).is_none());
    assert_eq!(slot(&w, HOTBAR.start + 1), Some(cap));
}
