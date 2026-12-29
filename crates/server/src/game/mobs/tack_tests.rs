//! What a mount wears and carries, and what is its own: never lost, never doubled.

use super::raise_tests::{dropped, farm, give, item, tend};
use crate::ecs::Entity;
use crate::game::mind_tests::minded;
use crate::game::tests::{World, wait};
use crate::game::vitals_tests::walk;
use crate::game::*;
use strata_core::inventory::{Click, ItemStack, SlotRef};
use strata_core::livestock::Gifts;
use strata_core::physics::MoveInput;
use strata_core::survival::engine;
use strata_protocol::{InventoryRequest, ServerMessage};

const SADDLE: &str = "strata:saddle";
const BAGS: &str = "strata:saddlebags";
const ARMOR: &str = "strata:diamond_horse_armor";

fn horse(w: &mut World) -> Entity {
    let horse = mob_tests::spawn(w, "strata:horse", [8.5, 64.0, 6.5]);
    w.game.give_owner(horse);
    wait(w, 3);
    w.game.take_messages();
    horse
}

fn put_on(w: &mut World, horse: Entity, name: &str) {
    give(w, name, 1);
    assert!(tend(w, horse), "{name}");
    assert!(w.game.held_item().is_none(), "{name} left the hand");
    wait(w, 3);
}

fn request(w: &mut World, request: InventoryRequest) {
    w.game
        .inventory_request(&w.loader, request, &|_, _| String::new());
}

fn click(w: &mut World, slot: usize, click: Click) {
    let slot = SlotRef::open(slot);
    request(w, InventoryRequest::Click { slot, click });
}

fn notices(w: &mut World) -> Vec<String> {
    let messages = w.game.take_messages().into_iter();
    messages
        .filter_map(|message| match message {
            ServerMessage::Notice(notice) => Some(notice.key),
            _ => None,
        })
        .collect()
}

/// How many there are in all: worn and carried by mounts, held by the player, on the ground.
fn count(w: &World, name: &str) -> u32 {
    let wanted = item(w, name);
    let of = |stacks: &[Option<ItemStack>]| -> u32 {
        (stacks.iter().flatten())
            .filter(|stack| stack.item == wanted)
            .map(|stack| u32::from(stack.count))
            .sum()
    };
    let inventory = w.game.ecs.inventories.get(w.game.player).unwrap();
    let carried = of(&inventory.slots.slots) + of(std::slice::from_ref(&inventory.cursor));
    let mounts: u32 = (w.game.ecs.mobs.iter())
        .map(|(_, mob)| of(&mob.tack.worn.slots) + of(&mob.tack.load.slots))
        .sum();
    carried + mounts + u32::from(dropped(w, name))
}

#[test]
fn a_wild_horse_takes_no_saddle_and_a_bare_one_no_rider() {
    let mut w = farm();
    let wild = mob_tests::spawn(&mut w, "strata:horse", [8.5, 64.0, 6.5]);
    give(&mut w, SADDLE, 1);
    assert!(!tend(&mut w, wild));
    assert!(notices(&mut w).contains(&"mount-wild".to_owned()));
    w.game.give_owner(wild);
    give(&mut w, "strata:stick", 1);
    assert!(!tend(&mut w, wild));
    assert!(notices(&mut w).contains(&"mount-bare".to_owned()));
    put_on(&mut w, wild, SADDLE);
    assert!(tend(&mut w, wild) && w.game.is_riding());
}

#[test]
fn apples_win_it_over_then_mend_it() {
    let mut w = farm();
    let horse = mob_tests::spawn(&mut w, "strata:horse", [8.5, 64.0, 6.5]);
    give(&mut w, "strata:apple", 20);
    let meals = (0..20).take_while(|_| {
        tend(&mut w, horse);
        wait(&mut w, 3);
        !w.game.is_tame(horse)
    });
    assert!((2..7).contains(&meals.count()));
    let health = w.game.ecs.healths.get_mut(horse).unwrap();
    health.current = 5.0;
    assert!(tend(&mut w, horse));
    assert_eq!(w.game.ecs.healths.get(horse).unwrap().current, 9.0);
}

#[test]
fn the_screen_shows_the_load_then_the_places_and_taking_the_bags_off_gives_the_load_back() {
    let mut w = farm();
    let horse = horse(&mut w);
    put_on(&mut w, horse, SADDLE);
    put_on(&mut w, horse, BAGS);
    assert!(tend(&mut w, horse), "in the saddle");
    request(&mut w, InventoryRequest::OpenMount);
    let opened = w.game.take_messages().into_iter().find_map(|m| match m {
        ServerMessage::ContainerOpened(opened) => Some(opened),
        _ => None,
    });
    let opened = opened.unwrap();
    assert_eq!((opened.contents.len(), opened.upgrades_at), (21, 18));
    give(&mut w, "strata:coal", 40);
    let hand = SlotRef::player(w.game.selected());
    let transfer = InventoryRequest::Click {
        slot: hand,
        click: Click::Transfer,
    };
    request(&mut w, transfer);
    assert!(w.game.held_item().is_none());
    assert_eq!(count(&w, "strata:coal"), 40);
    // A saddle does not fit where the armour goes.
    click(&mut w, 18, Click::Primary);
    click(&mut w, 19, Click::Primary);
    let mob = w.game.ecs.mobs.get(horse).unwrap();
    assert!(mob.tack.worn.get(1).is_none());
    click(&mut w, 18, Click::Primary);
    click(&mut w, 20, Click::Primary);
    let mob = w.game.ecs.mobs.get(horse).unwrap();
    assert_eq!(mob.tack.load.len(), 0);
    for (name, wanted) in [("strata:coal", 40), (SADDLE, 1), (BAGS, 1)] {
        assert_eq!(count(&w, name), wanted, "{name}");
    }
    let messages = w.game.take_messages();
    let resized =
        |m: &ServerMessage| matches!(m, ServerMessage::ContainerUpgraded { upgrades_at: 0, .. });
    assert!(messages.iter().any(resized));
}

#[test]
fn killed_it_drops_all_it_wears_and_carries_once() {
    let mut w = farm();
    let horse = horse(&mut w);
    for piece in [SADDLE, ARMOR, BAGS] {
        put_on(&mut w, horse, piece);
    }
    assert!(w.game.open_mount(&w.loader, horse));
    let coal = ItemStack::new(item(&w, "strata:coal"), 33, &w.game.rules);
    w.game.ecs.mobs.get_mut(horse).unwrap().tack.load.slots[4] = Some(coal);
    w.game.ecs.healths.get_mut(horse).unwrap().current = 0.0;
    wait(&mut w, 40);
    assert!(w.game.ecs.mobs.get(horse).is_none());
    assert!(w.game.ecs.windows.get(w.game.player).is_none());
    for (name, wanted) in [("strata:coal", 33), (SADDLE, 1), (ARMOR, 1), (BAGS, 1)] {
        assert_eq!(count(&w, name), wanted, "{name}");
    }
}

#[test]
fn a_save_keeps_its_harness_its_load_and_what_it_was_born_with() {
    let mut w = farm();
    let horse = horse(&mut w);
    put_on(&mut w, horse, SADDLE);
    put_on(&mut w, horse, BAGS);
    let coal = ItemStack::new(item(&w, "strata:coal"), 33, &w.game.rules);
    let mob = w.game.ecs.mobs.get_mut(horse).unwrap();
    mob.tack.load.slots[4] = Some(coal);
    mob.rearing.gifts = Some(Gifts {
        speed: 0.25,
        jump: 0.5,
        health: 1.0,
    });
    mob.rearing.hide = Some(3);
    mob.rearing.known = 2;
    let (tack, rearing) = (mob.tack.clone(), mob.rearing);
    w.game.fit_health(horse);
    assert_eq!(w.game.ecs.healths.get(horse).unwrap().max, 30.0);
    let (column, saved) = w.game.saved_mobs().remove(0);
    w.game.ecs.mobs.get_mut(horse).unwrap().tack = Default::default();
    w.game.remove_mob(horse);
    w.loader.mobs.put(column, saved);
    w.game.wake_column_mobs(&mut w.loader, column);
    let (woken, mob) = w.game.ecs.mobs.iter().next().unwrap();
    assert_eq!(mob.tack, tack);
    let own = |r: &crate::ecs::Rearing| (r.gifts, r.hide, r.known, r.tame);
    assert_eq!(own(&mob.rearing), own(&rearing));
    assert_eq!(w.game.ecs.healths.get(woken).unwrap().max, 30.0);
    assert_eq!(dropped(&w, SADDLE), 0);
}

#[test]
fn a_column_that_unloads_takes_the_harness_with_it() {
    let mut w = farm();
    let horse = horse(&mut w);
    put_on(&mut w, horse, SADDLE);
    w.game.ecs.bodies.get_mut(horse).unwrap().position.x = 5000.5;
    wait(&mut w, 2);
    assert!(w.game.ecs.mobs.get(horse).is_none());
    assert_eq!(count(&w, SADDLE), 0, "neither dropped nor given back");
}

#[test]
fn armour_spares_it_and_riding_tells_what_it_can_do() {
    let mut w = farm();
    let horse = horse(&mut w);
    let bite = engine("attack");
    let bare = w.game.hurt(horse, &bite, 6.0);
    wait(&mut w, 30);
    put_on(&mut w, horse, ARMOR);
    let armoured = w.game.hurt(horse, &bite, 6.0);
    assert!(armoured < bare * 0.6, "{armoured} {bare}");
    put_on(&mut w, horse, SADDLE);
    assert_eq!(w.game.known_traits(horse), [None; 3]);
    assert!(tend(&mut w, horse));
    walk(&mut w, MoveInput::default(), 2);
    assert!(w.game.known_traits(horse)[2].is_some());
    let jump = MoveInput {
        jump: true,
        ..MoveInput::default()
    };
    walk(&mut w, jump, 25);
    walk(&mut w, MoveInput::default(), 2);
    assert!(w.game.known_traits(horse)[1].is_some());
    assert!(notices(&mut w).contains(&"mount-knows-jump".to_owned()));
    // Round the farm at a gallop.
    for tick in 0..240 {
        let round = MoveInput {
            wish: [0.0, 1.0],
            sprint: true,
            yaw: tick as f32 * 0.1,
            ..MoveInput::default()
        };
        walk(&mut w, round, 1);
    }
    assert!(w.game.known_traits(horse)[0].is_some());
}

#[test]
fn a_foal_takes_after_its_parents() {
    let mut w = farm();
    let parents = [6.5, 8.5].map(|x| mob_tests::spawn(&mut w, "strata:horse", [x, 64.0, 6.5]));
    for parent in parents {
        let rearing = &mut w.game.ecs.mobs.get_mut(parent).unwrap().rearing;
        rearing.hide = Some(2);
        rearing.gifts = Some(Gifts {
            speed: 0.9,
            jump: 0.1,
            health: 0.5,
        });
        w.game.give_owner(parent);
        give(&mut w, "strata:apple", 1);
        assert!(tend(&mut w, parent));
        wait(&mut w, 3);
    }
    wait(&mut w, 60);
    let foal = (w.game.ecs.mobs.iter()).find(|(_, mob)| mob.rearing.is_young());
    let (foal, mob) = foal.unwrap();
    let gifts = mob.rearing.gifts.unwrap();
    assert!(gifts.speed >= 0.78 && gifts.jump <= 0.22, "{gifts:?}");
    assert!(w.game.is_tame(foal));
    let species = w.game.rules.mob(mob.kind).unwrap().health;
    let most = w.game.ecs.healths.get(foal).unwrap().max;
    assert!(most > species, "its own health: {most}");
}

#[test]
fn nobody_stays_on_a_horse_whose_saddle_is_gone() {
    let mut w = farm();
    let horse = horse(&mut w);
    put_on(&mut w, horse, SADDLE);
    assert!(tend(&mut w, horse) && w.game.is_riding());
    let ridden = w.game.saved_mobs().remove(0);
    request(&mut w, InventoryRequest::OpenMount);
    click(&mut w, 0, Click::Transfer);
    wait(&mut w, 1);
    assert!(!w.game.is_riding());
    assert_eq!(count(&w, SADDLE), 1);
    // A save that says « ridden » of a bare one.
    w.game.remove_mob(horse);
    let (column, mut saved) = ridden;
    let worn = engine("worn");
    assert!(saved.data.0.remove(&worn).is_some());
    w.loader.mobs.put(column, saved);
    w.game.wake_column_mobs(&mut w.loader, column);
    assert_eq!(w.game.ecs.mobs.iter().count(), 1);
    assert!(!w.game.is_riding());
}

#[test]
fn a_wild_horse_keeps_away_but_comes_to_an_apple() {
    let mut w = minded([8.5, 64.0, 8.5]);
    w.game.daylight = 1.0;
    let horse = mob_tests::spawn(&mut w, "strata:horse", [8.5, 64.0, 5.5]);
    let away = |w: &World| {
        let player = w.game.player_body().unwrap().position;
        player.distance(mob_tests::body(w, horse).position)
    };
    let start = away(&w);
    let furthest = (0..300).fold(0.0_f64, |most, _| {
        wait(&mut w, 1);
        most.max(away(&w))
    });
    assert!(furthest > start + 2.0, "{start} {furthest}");
    give(&mut w, "strata:apple", 20);
    let nearest = (0..400).fold(f64::MAX, |least, _| {
        wait(&mut w, 1);
        least.min(away(&w))
    });
    assert!(nearest < 3.5, "{nearest}");
    let won = (0..8).any(|_| {
        tend(&mut w, horse);
        wait(&mut w, 40);
        w.game.is_tame(horse)
    });
    assert!(won);
}
