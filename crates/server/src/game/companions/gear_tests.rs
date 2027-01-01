//! What a companion wears: worth something, seen, and never lost nor doubled, whatever
//! becomes of the companion, its owner or the screen.

use super::Absence;
use super::order_tests::{ask, camp, health, pet};
use crate::ecs::Entity;
use crate::game::mob_tests::spawn;
use crate::game::mobs::raise_tests::{dropped, farm, give, item, tend};
use crate::game::tests::{World, wait};
use crate::game::vitals_tests::place_body;
use crate::save::SavedValue;
use glam::DVec3;
use strata_core::companion::Order;
use strata_core::companion_gear::Deed;
use strata_core::inventory::{Click, Container, ItemStack, SlotRef};
use strata_core::survival::engine;
use strata_core::upgrade::with_upgrade;
use strata_protocol::{
    CompanionKey, CompanionRequest, GameMode, InventoryRequest, MountSheet, ServerMessage,
};

const ARMOR: &str = "strata:iron_companion_armor";
const COLLAR: &str = "strata:gold_collar";
const HARNESS: &str = "strata:companion_harness";
const PIECES: [&str; 3] = [ARMOR, COLLAR, HARNESS];

/// A wolf with a piece in each place, its collar improved.
fn dressed(w: &mut World) -> Entity {
    let wolf = pet(w, 8.5);
    for name in PIECES {
        give(w, name, 1);
        if name == COLLAR {
            let vigour = "strata:companion_vigour".parse().unwrap();
            let slot = w.game.selected();
            let inventory = w.game.ecs.inventories.get_mut(w.game.player).unwrap();
            let held = inventory.slots.slots[slot].as_mut().unwrap();
            *held = with_upgrade(held, &vigour, 3);
        }
        assert!(tend(w, wolf), "{name}");
        wait(w, 3);
    }
    wolf
}

fn count_in(stacks: &Container, w: &World, name: &str) -> u32 {
    stacks.count(item(w, name))
}

/// Worn here or away, in the hands of the players, and on the ground.
fn count(w: &World, name: &str) -> u32 {
    let here = w.game.ecs.mobs.iter();
    let here: u32 = here.map(|(_, mob)| count_in(&mob.tack.worn, w, name)).sum();
    let away = w.game.companions.away.iter();
    let away: u32 = away
        .map(|one| count_in(&w.game.tack_from(&one.mob.data).worn, w, name))
        .sum();
    let players: u32 = (w.game.ecs.inventories.iter())
        .map(|(_, inventory)| {
            let cursor = inventory.cursor.iter();
            let carried = cursor.filter(|stack| stack.item == item(w, name));
            count_in(&inventory.slots, w, name) + carried.count() as u32
        })
        .sum();
    here + away + players + u32::from(dropped(w, name))
}

#[track_caller]
fn one_of_each(w: &World) {
    assert_eq!(PIECES.map(|name| count(w, name)), [1; 3]);
}

fn tame(w: &World) -> Entity {
    let mut mobs = w.game.ecs.mobs.iter();
    mobs.find(|(_, mob)| mob.rearing.tame).unwrap().0
}

fn click(w: &mut World, slot: usize, click: Click) {
    let slot = SlotRef::open(slot);
    let request = InventoryRequest::Click { slot, click };
    (w.game).inventory_request(&w.loader, request, &|_, _| String::new());
}

fn is_open(w: &World) -> bool {
    w.game.ecs.windows.get(w.game.player).is_some()
}

fn sheet(w: &mut World, one: Entity) -> MountSheet {
    w.game.take_messages();
    assert!(w.game.open_mount(&w.loader, one));
    let messages = w.game.take_messages().into_iter();
    let mut opened = messages.filter_map(|message| match message {
        ServerMessage::ContainerOpened(opened) => opened.mount,
        _ => None,
    });
    opened.next().unwrap()
}

#[test]
fn armour_counts_and_more_health_does_not_heal() {
    let mut w = camp();
    let bare = pet(&mut w, 10.5);
    let wolf = dressed(&mut w);
    // 16, the collar gives 6, its upgrade 30 %.
    let most = w.game.ecs.healths.get(wolf).unwrap();
    assert_eq!((most.current, most.max), (16.0, 29.0));
    let view = w.game.companions_view();
    let shares: Vec<u8> = view.list.iter().map(|one| one.health).collect();
    assert!(shares.contains(&56) && shares.contains(&100), "{shares:?}");
    let blow = |w: &mut World, one| w.game.hurt(one, &engine("attack"), 6.0);
    let (hard, soft) = (blow(&mut w, bare), blow(&mut w, wolf));
    assert!(soft < hard * 0.8, "{soft} {hard}");
    // Taken off, what no longer fits is gone.
    w.game.ecs.healths.get_mut(wolf).unwrap().current = 29.0;
    assert!(w.game.open_mount(&w.loader, wolf));
    click(&mut w, 1, Click::Transfer);
    assert_eq!(health(&w, wolf), 16.0);
    one_of_each(&w);
}

#[test]
fn fangs_bite_harder() {
    let mut w = camp();
    let wolf = pet(&mut w, 8.5);
    let zombie = spawn(&mut w, "strata:zombie", [8.5, 64.0, 5.5]);
    w.game.order_mob(zombie, true);
    let harness = ItemStack::new(item(&w, HARNESS), 1, &w.game.rules);
    let harness = with_upgrade(&harness, &"strata:companion_fangs".parse().unwrap(), 3);
    let tack = &mut w.game.ecs.mobs.get_mut(wolf).unwrap().tack;
    tack.worn.slots = vec![None, None, Some(harness)];
    assert!(w.game.open_mount(&w.loader, wolf));
    ask(&mut w, Some(wolf), Order::Attack, Some(zombie));
    let full = health(&w, zombie);
    let first = (0..200).find_map(|_| {
        wait(&mut w, 1);
        let lost = full - health(&w, zombie);
        (lost > 0.0).then_some(lost)
    });
    assert!((first.unwrap() - 5.4).abs() < 0.01, "{first:?}");
}

#[test]
fn what_it_is_worth_is_found_out() {
    let mut w = camp();
    let wolf = dressed(&mut w);
    w.game.take_messages();
    w.game.ecs.mobs.get_mut(wolf).unwrap().rearing.known = 0;
    let unknown = sheet(&mut w, wolf);
    let companion = unknown.companion.unwrap();
    assert_eq!((unknown.speed, unknown.health), (None, None));
    assert_eq!(companion.protection, None);
    assert_eq!(companion.deeds, [(Deed::Strikes, None)]);
    w.game.hurt(wolf, &engine("attack"), 2.0);
    let known = sheet(&mut w, wolf);
    assert_eq!(known.health, Some(29.0));
    assert_eq!(known.companion.unwrap().protection, Some(10));
    w.game.set_mode(GameMode::Creative);
    let all = sheet(&mut w, wolf);
    assert_eq!(all.companion.unwrap().deeds, [(Deed::Strikes, Some(4.0))]);
    assert!(all.speed.is_some());
}

#[test]
fn neither_a_wild_nor_a_young_one_is_dressed_and_a_place_takes_one_piece() {
    let mut w = farm();
    let wolf = spawn(&mut w, "strata:wolf", [8.5, 64.0, 6.5]);
    give(&mut w, COLLAR, 1);
    tend(&mut w, wolf);
    assert_eq!(dropped(&w, COLLAR), 0);
    assert!(w.game.held_item().is_some(), "wild");
    w.game.give_owner(wolf);
    w.game.make_young(wolf);
    assert!(!w.game.open_mount(&w.loader, wolf));
    tend(&mut w, wolf);
    assert!(w.game.held_item().is_some(), "young");
    w.game.remove_mob(wolf);
    let wolf = pet(&mut w, 8.5);
    assert!(tend(&mut w, wolf));
    give(&mut w, COLLAR, 1);
    wait(&mut w, 3);
    tend(&mut w, wolf);
    assert!(w.game.held_item().is_some(), "it has a collar");
    assert_eq!(count(&w, COLLAR), 2);
}

#[test]
fn sent_home_and_called_back_it_keeps_all() {
    let mut w = camp();
    let wolf = dressed(&mut w);
    let tack = w.game.ecs.mobs.get(wolf).unwrap().tack.clone();
    give(&mut w, "strata:whistle", 1);
    let away = CompanionRequest::PutAway(CompanionKey::Here(wolf.net()));
    w.game.companion_request(away);
    w.game.companion_request(away);
    assert_eq!(w.game.saved_companions().len(), 1);
    one_of_each(&w);
    let view = w.game.companions_view();
    assert_eq!(view.list[0].health, 56, "of all it has with its collar");
    w.game.companions.away[0].absence = Absence::Lost;
    place_body(&mut w, DVec3::new(8.5, 64.0, 8.5));
    wait(&mut w, 65);
    let back = tame(&w);
    assert_eq!(w.game.ecs.mobs.get(back).unwrap().tack, tack);
    assert_eq!(w.game.ecs.healths.get(back).unwrap().max, 29.0);
    one_of_each(&w);
}

#[test]
fn beaten_it_goes_home_with_all_and_dying_it_leaves_all_once() {
    for rests in [true, false] {
        let mut w = camp();
        w.game.set_companions_rest(rests);
        let wolf = dressed(&mut w);
        w.game.hurt(wolf, &engine("attack"), 1000.0);
        wait(&mut w, 2);
        assert!(w.game.ecs.mobs.get(wolf).is_none());
        assert_eq!(w.game.saved_companions().len(), usize::from(rests));
        assert_eq!(dropped(&w, ARMOR), u16::from(!rests), "rests: {rests}");
        one_of_each(&w);
    }
}

#[test]
fn a_column_that_unloads_keeps_what_the_one_who_waits_wears() {
    let mut w = camp();
    let wolf = dressed(&mut w);
    ask(&mut w, Some(wolf), Order::Stay, None);
    let tack = w.game.ecs.mobs.get(wolf).unwrap().tack.clone();
    w.game.ecs.bodies.get_mut(wolf).unwrap().position.x = 5000.5;
    wait(&mut w, 1);
    assert!(w.game.ecs.mobs.get(wolf).is_none());
    assert_eq!(PIECES.map(|name| count(&w, name)), [0; 3], "none falls");
    let column = strata_core::coords::BlockPos::new(5000, 64, 6).column();
    w.game.wake_column_mobs(&mut w.loader, column);
    assert_eq!(w.game.ecs.mobs.get(tame(&w)).unwrap().tack, tack);
    one_of_each(&w);
}

#[test]
fn following_it_leaves_a_column_that_unloads_with_all() {
    let mut w = camp();
    let wolf = dressed(&mut w);
    w.game.ecs.bodies.get_mut(wolf).unwrap().position.x = 5000.5;
    wait(&mut w, 1);
    assert_eq!(w.game.saved_companions().len(), 1);
    one_of_each(&w);
}

#[test]
fn saved_here_or_away_it_wakes_with_all() {
    let mut w = camp();
    let wolf = dressed(&mut w);
    let (column, saved) = w.game.saved_mobs().remove(0);
    w.game.ecs.mobs.get_mut(wolf).unwrap().tack = Default::default();
    w.game.remove_mob(wolf);
    w.loader.mobs.put(column, saved.clone());
    w.game.wake_column_mobs(&mut w.loader, column);
    one_of_each(&w);
    let woken = tame(&w);
    assert_eq!(w.game.ecs.healths.get(woken).unwrap().max, 29.0);
    w.game.ecs.mobs.get_mut(woken).unwrap().tack = Default::default();
    w.game.remove_mob(woken);
    w.game.restore_companions(vec![(saved, Absence::Lost)]);
    let again = w.game.saved_companions();
    w.game.companions.away.clear();
    w.game.restore_companions(again);
    one_of_each(&w);
    place_body(&mut w, DVec3::new(8.5, 64.0, 8.5));
    wait(&mut w, 65);
    assert_eq!(w.game.saved_companions().len(), 0);
    one_of_each(&w);
}

#[test]
fn one_of_an_older_save_wears_nothing_and_may_be_dressed() {
    let mut w = camp();
    let wolf = pet(&mut w, 8.5);
    let (column, saved) = w.game.saved_mobs().remove(0);
    assert!(!saved.data.0.contains_key(&engine("worn")));
    w.game.remove_mob(wolf);
    w.loader.mobs.put(column, saved);
    w.game.wake_column_mobs(&mut w.loader, column);
    let wolf = tame(&w);
    assert_eq!(w.game.ecs.healths.get(wolf).unwrap().max, 16.0);
    give(&mut w, HARNESS, 1);
    assert!(tend(&mut w, wolf));
    assert_eq!(count(&w, HARNESS), 1);
}

#[test]
fn another_owner_gets_it_dressed_and_the_screen_closes() {
    let mut w = camp();
    let wolf = dressed(&mut w);
    assert!(w.game.open_mount(&w.loader, wolf));
    let mob = w.game.ecs.mobs.get_mut(wolf).unwrap();
    let other = SavedValue::Text("someone else".to_owned());
    mob.data.0.insert(engine("owner"), other);
    click(&mut w, 0, Click::Primary);
    assert!(!is_open(&w) && !w.game.open_mount(&w.loader, wolf));
    let worn = &w.game.ecs.mobs.get(wolf).unwrap().tack.worn;
    assert_eq!(worn.slots.iter().flatten().count(), 3);
    one_of_each(&w);
}

#[test]
fn it_leaves_while_its_screen_is_open_with_a_piece_in_hand() {
    for beaten in [false, true] {
        let mut w = camp();
        let wolf = dressed(&mut w);
        give(&mut w, "strata:whistle", 1);
        assert!(w.game.open_mount(&w.loader, wolf));
        click(&mut w, 0, Click::Primary);
        match beaten {
            true => {
                w.game.hurt(wolf, &engine("attack"), 1000.0);
                w.game.settle_mob(wolf);
            }
            false => {
                let key = CompanionKey::Here(wolf.net());
                w.game.companion_request(CompanionRequest::PutAway(key));
            }
        }
        assert!(w.game.ecs.mobs.get(wolf).is_none());
        for slot in 0..3 {
            click(&mut w, slot, Click::Primary);
            click(&mut w, slot, Click::Transfer);
        }
        wait(&mut w, 2);
        assert!(!is_open(&w), "beaten: {beaten}");
        one_of_each(&w);
    }
}

#[test]
fn its_owner_dies_with_its_screen_open() {
    let mut w = camp();
    let wolf = dressed(&mut w);
    assert!(w.game.open_mount(&w.loader, wolf));
    click(&mut w, 0, Click::Primary);
    let player = w.game.player;
    w.game.hurt(player, &engine("attack"), 1000.0);
    wait(&mut w, 2);
    assert!(w.game.is_dead() && !is_open(&w));
    assert_eq!((count(&w, COLLAR), count(&w, HARNESS)), (1, 1));
    let worn = &w.game.ecs.mobs.get(wolf).unwrap().tack.worn;
    assert!(
        worn.get(0).is_none(),
        "the armour was in the hand of the dead"
    );
}

/// The game knows one player so far: each of the two is it in turn.
#[test]
fn two_players_on_the_same_screen_share_one_of_each() {
    let mut w = camp();
    let wolf = dressed(&mut w);
    let one = w.game.player;
    let other = w.game.ecs.entities.spawn();
    let ecs = &mut w.game.ecs;
    let body = *ecs.bodies.get(one).unwrap();
    ecs.bodies.insert(other, body);
    ecs.inventories.insert(other, Default::default());
    let control = ecs.controls.get(one).unwrap().clone();
    ecs.controls.insert(other, control);
    for player in [one, other] {
        w.game.player = player;
        assert!(w.game.open_mount(&w.loader, wolf));
    }
    for slot in 0..3 {
        for player in [one, other, one] {
            w.game.player = player;
            click(&mut w, slot, Click::Transfer);
        }
    }
    one_of_each(&w);
    let worn = &w.game.ecs.mobs.get(wolf).unwrap().tack.worn;
    assert_eq!(worn.slots.iter().flatten().count(), 0);
}
