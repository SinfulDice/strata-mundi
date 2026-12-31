//! What a ferret cannot deliver, and what becomes of what it carries.

use super::aid_tests::{carried, picks_up, put};
use super::order_tests::camp;
use super::species_tests::tamed;
use crate::ecs::Entity;
use crate::game::bag_tests::{contents, slot};
use crate::game::mob_tests::fill;
use crate::game::mobs::raise_tests::{dropped, item};
use crate::game::tests::{World, wait};
use crate::game::vitals_tests::place_body;
use glam::DVec3;
use strata_core::inventory::ItemStack;

const COAL: &str = "strata:coal";

fn ferret(w: &mut World) -> Entity {
    tamed(w, "strata:ferret", [8.5, 64.0, 6.5])
}

fn fill_up(w: &mut World) {
    let stick = ItemStack::new(item(w, "strata:stick"), 64, &w.game.rules);
    w.game.with_inventory(
        |inventory, rules| {
            while inventory.give(stick.clone(), rules).is_none() {}
        },
    );
}

fn is_carried(w: &World) -> bool {
    let mut drops = w.game.ecs.drops.iter();
    drops.any(|(_, drop)| drop.carrier.is_some())
}

#[test]
fn it_lets_be_what_it_cannot_bring_to_its_owner() {
    let mut w = camp();
    ferret(&mut w);
    fill(&mut w, [8, 64, 12], [8, 69, 12], "strata:stone");
    place_body(&mut w, DVec3::new(8.5, 70.0, 12.5));
    put(&mut w, COAL, [13.5, 64.0, 8.5]);
    let (mut carries, mut taken) = (false, 0);
    for _ in 0..560 {
        wait(&mut w, 1);
        let now = is_carried(&w);
        taken += u32::from(now && !carries);
        carries = now;
    }
    assert_eq!(taken, 1);
    assert_eq!(dropped(&w, COAL), 3);
}

#[test]
fn it_brings_what_only_a_pouch_has_room_for() {
    let mut w = camp();
    ferret(&mut w);
    let pouch = ItemStack::new(item(&w, "strata:seed_pouch"), 1, &w.game.rules);
    (w.game).with_inventory(|inventory, _| inventory.slots.slots[4] = Some(pouch));
    fill_up(&mut w);
    put(&mut w, "strata:poppy", [13.5, 64.0, 8.5]);
    put(&mut w, COAL, [3.5, 64.0, 8.5]);
    wait(&mut w, 300);
    let pouch = slot(&w, 4).unwrap();
    let held = contents(&w, &pouch).storage;
    assert_eq!(held.count(item(&w, "strata:poppy")), 3);
    assert_eq!(dropped(&w, COAL), 3);
}

#[test]
fn what_it_carries_falls_when_it_is_sent_somewhere_by_hand() {
    let mut w = camp();
    let ferret = ferret(&mut w);
    put(&mut w, COAL, [17.5, 64.0, 8.5]);
    picks_up(&mut w);
    w.game.order_mob(ferret, true);
    assert!(!is_carried(&w));
    assert_eq!(dropped(&w, COAL), 3);
}

#[test]
fn an_inventory_that_fills_up_on_the_way_costs_nothing() {
    let mut w = camp();
    ferret(&mut w);
    put(&mut w, COAL, [17.5, 64.0, 8.5]);
    picks_up(&mut w);
    fill_up(&mut w);
    // Room for one of the three.
    let coal = ItemStack::new(item(&w, COAL), 62, &w.game.rules);
    (w.game).with_inventory(|inventory, _| inventory.slots.slots[3] = Some(coal));
    for _ in 0..200 {
        wait(&mut w, 1);
        let all = carried(&w, COAL) + u32::from(dropped(&w, COAL));
        assert_eq!(all, 65);
    }
    assert_eq!((carried(&w, COAL), dropped(&w, COAL)), (64, 1));
    assert!(!is_carried(&w), "it does not try again and again");
}

#[test]
fn saved_on_the_way_a_thing_is_there_once() {
    let mut w = camp();
    ferret(&mut w);
    put(&mut w, COAL, [17.5, 64.0, 8.5]);
    picks_up(&mut w);
    let (drops, mobs) = (w.game.saved_drops(), w.game.saved_mobs());
    let mut back = camp();
    back.game.restore_drops(drops);
    let (column, saved) = mobs.into_iter().next().unwrap();
    back.loader.mobs.put(column, saved);
    back.game.wake_column_mobs(&mut back.loader, column);
    assert!(!is_carried(&back));
    assert_eq!(dropped(&back, COAL), 3);
    wait(&mut back, 300);
    assert_eq!((carried(&back, COAL), dropped(&back, COAL)), (3, 0));
}
