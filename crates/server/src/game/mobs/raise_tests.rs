//! Feeding, breeding, growing up, shearing, dyeing and milking.

use super::Game;
use crate::ecs::{Entity, Rearing};
use crate::game::GameMode;
use crate::game::mind_tests::awaken;
use crate::game::mob_tests::{body, field, spawn, state};
use crate::game::tests::{World, hold, wait};
use crate::game::vitals_tests::place_body;
use glam::DVec3;
use strata_core::content::ItemId;
use strata_core::inventory::ItemStack;
use strata_protocol::{EntityAction, ServerMessage, WorldAction};

/// The player on the field among creatures that do not think, in survival.
pub(in crate::game) fn farm() -> World {
    farm_of(field())
}

pub(in crate::game) fn farm_of(mut w: World) -> World {
    w.game.set_mode(GameMode::Survival);
    place_body(&mut w, DVec3::new(8.5, 64.0, 8.5));
    w
}

pub(in crate::game) fn item(w: &World, name: &str) -> ItemId {
    w.content.items.key(&name.parse().unwrap()).unwrap()
}

pub(in crate::game) fn give(w: &mut World, name: &str, count: u16) {
    let id = item(w, name);
    hold(w, Some(id));
    w.game.with_inventory(|inventory, rules| {
        *inventory.selected_slot_mut() = Some(ItemStack::new(id, count, rules));
    });
}

/// Right clicks on it with what is in hand; whether it did anything.
pub(in crate::game) fn tend(w: &mut World, mob: Entity) -> bool {
    wait(w, 2);
    w.game.interact_entity(&w.loader, mob.net())
}

fn click(w: &mut World, action: WorldAction) {
    let World { game, loader, .. } = w;
    game.request_action(loader, strata_protocol::ActionId(1), action);
    wait(w, 2);
}

fn left(w: &World) -> u16 {
    w.game.held_stack_count().unwrap_or(0)
}

pub(super) fn rearing(w: &World, mob: Entity) -> Rearing {
    state(w, mob).rearing
}

fn edit(w: &mut World, mob: Entity, change: impl FnOnce(&mut Rearing)) {
    change(&mut w.game.ecs.mobs.get_mut(mob).unwrap().rearing);
}

pub(in crate::game) fn dropped(w: &World, name: &str) -> u16 {
    let id = item(w, name);
    let drops = w.game.ecs.drops.iter();
    drops
        .filter(|(_, drop)| drop.stack.item == id)
        .map(|(_, drop)| drop.stack.count)
        .sum()
}

pub(super) fn color(w: &World, dye: &str) -> Option<u8> {
    let kind = w.content.entities.key(&"strata:sheep".parse().unwrap());
    let coat = w.content.livestock[&kind.unwrap()].coat.as_ref().unwrap();
    coat.color_of(&dye.parse().unwrap())
}

fn young(w: &World) -> Vec<Entity> {
    let mobs = w.game.ecs.mobs.iter();
    mobs.filter(|(_, mob)| mob.rearing.is_young())
        .map(|(entity, _)| entity)
        .collect()
}

fn pair(w: &mut World, name: &str) -> [Entity; 2] {
    [7.0, 8.2].map(|x| spawn(w, name, [x, 64.0, 6.5]))
}

#[test]
fn two_fed_cows_have_one_calf_and_rest() {
    let mut w = farm();
    let cows = pair(&mut w, "strata:cow");
    give(&mut w, "strata:tall_grass", 10);
    assert!(tend(&mut w, cows[0]));
    assert!(!tend(&mut w, cows[0]), "already fed: nothing is eaten");
    assert_eq!(left(&w), 9);
    wait(&mut w, 40);
    assert!(young(&w).is_empty(), "alone");
    assert!(tend(&mut w, cows[1]));
    wait(&mut w, 25);
    let born = young(&w);
    assert_eq!((born.len(), left(&w)), (1, 8));
    let calf = born[0];
    assert!((state(&w, calf).scale - 0.5).abs() < 1e-6);
    assert!(state(&w, calf).is_kept());
    let points = w.game.experience(w.game.player).points + w.game.ecs.orbs.len() as u32;
    assert!(points > 0, "the player's doing");
    for cow in cows {
        assert!(!tend(&mut w, cow), "at rest");
    }
    wait(&mut w, 100);
    assert_eq!((young(&w).len(), left(&w)), (1, 8));
    for cow in cows {
        let age = state(&w, cow).age;
        edit(&mut w, cow, |rearing| rearing.rests_until = age);
        assert!(tend(&mut w, cow));
    }
    wait(&mut w, 25);
    assert_eq!(young(&w).len(), 2);
}

#[test]
fn only_what_it_eats_and_never_another_species() {
    let mut w = farm();
    let cow = spawn(&mut w, "strata:cow", [7.0, 64.0, 6.5]);
    let pig = spawn(&mut w, "strata:pig", [8.4, 64.0, 6.5]);
    give(&mut w, "strata:bread", 5);
    assert!(!tend(&mut w, cow));
    assert!(tend(&mut w, pig));
    give(&mut w, "strata:fern", 5);
    assert!(tend(&mut w, cow));
    wait(&mut w, 40);
    assert!(young(&w).is_empty());
}

#[test]
fn a_calf_grows_and_faster_when_fed() {
    let mut w = farm();
    let calf = spawn(&mut w, "strata:cow", [8.5, 64.0, 6.5]);
    assert!(w.game.make_young(calf));
    let grown_at = |w: &World| rearing(w, calf).grown_at;
    let before = grown_at(&w).unwrap();
    assert_eq!(before, 1200 * 20);
    give(&mut w, "strata:fern", 3);
    assert!(tend(&mut w, calf));
    let after = grown_at(&w).unwrap();
    assert!((2300..2500).contains(&(before - after)), "a tenth");
    assert!(rearing(&w, calf).loves_until == 0, "too young");
    edit(&mut w, calf, |rearing| {
        rearing.grown_at = Some(1200 * 20 / 2)
    });
    wait(&mut w, 25);
    let half = state(&w, calf).scale;
    assert!((0.55..0.65).contains(&half), "{half}");
    let age = state(&w, calf).age;
    edit(&mut w, calf, |rearing| rearing.grown_at = Some(age + 5));
    wait(&mut w, 30);
    assert_eq!((grown_at(&w), state(&w, calf).scale), (None, 1.0));
    assert!((body(&w, calf).stature.height - 1.4).abs() < 1e-6);
}

#[test]
fn a_crowd_has_no_more_young() {
    let mut w = farm();
    let kind = w.content.entities.key(&"strata:cow".parse().unwrap());
    let most = w.content.livestock[&kind.unwrap()].breeding.unwrap().most;
    for index in 0..most {
        let at = [
            f64::from(index % 6) * 1.5,
            64.0,
            12.0 + f64::from(index / 6),
        ];
        spawn(&mut w, "strata:cow", at);
    }
    let cow = spawn(&mut w, "strata:cow", [8.5, 64.0, 6.5]);
    give(&mut w, "strata:fern", 3);
    w.game.take_messages();
    assert!(!tend(&mut w, cow));
    assert_eq!(left(&w), 3);
    let told = w.game.take_messages();
    assert!(told.iter().any(|m| matches!(m, ServerMessage::Notice(_))));
}

#[test]
fn a_farm_stays_within_the_limit_of_creatures() {
    let mut w = farm();
    w.game.set_creature_limit(0);
    for index in 0..16 {
        // Far enough not to be a crowd of its own species.
        let name = ["strata:cow", "strata:pig"][index % 2];
        spawn(&mut w, name, [-14.0 + index as f64 * 1.6, 64.0, 20.0]);
    }
    let cow = spawn(&mut w, "strata:cow", [8.5, 64.0, 6.5]);
    give(&mut w, "strata:fern", 3);
    assert!(!tend(&mut w, cow), "sixteen at least, whatever the setting");
    w.game.set_creature_limit(200);
    assert!(tend(&mut w, cow));
}

#[test]
fn a_shorn_sheep_gives_its_wool_once() {
    let mut w = farm();
    let sheep = spawn(&mut w, "strata:sheep", [8.5, 64.0, 6.5]);
    let blue = color(&w, "strata:blue");
    edit(&mut w, sheep, |rearing| rearing.coat = blue);
    give(&mut w, "strata:shears", 1);
    assert!(tend(&mut w, sheep));
    let wool = dropped(&w, "strata:blue_wool");
    assert!((1..=3).contains(&wool), "{wool}");
    assert!(!tend(&mut w, sheep));
    assert_eq!(dropped(&w, "strata:blue_wool"), wool);
    let worn = w.game.held_stack().unwrap().durability;
    assert_eq!(worn, Some(237), "one use");
    let lamb = spawn(&mut w, "strata:sheep", [7.0, 64.0, 6.5]);
    w.game.make_young(lamb);
    assert!(!tend(&mut w, lamb), "too young");
}

#[test]
fn a_dye_colours_it_and_is_used_up_once() {
    let mut w = farm();
    let sheep = spawn(&mut w, "strata:sheep", [8.5, 64.0, 6.5]);
    give(&mut w, "strata:red_dye", 4);
    assert!(tend(&mut w, sheep));
    assert_eq!(
        (rearing(&w, sheep).coat, left(&w)),
        (color(&w, "strata:red"), 3)
    );
    assert!(!tend(&mut w, sheep), "already red");
    edit(&mut w, sheep, |rearing| rearing.shorn = true);
    give(&mut w, "strata:blue_dye", 4);
    assert!(!tend(&mut w, sheep), "nothing to dye");
    assert_eq!(left(&w), 4);
    let cow = spawn(&mut w, "strata:cow", [7.0, 64.0, 6.5]);
    assert!(!tend(&mut w, cow));
}

#[test]
fn the_lamb_has_the_colour_its_parents_make() {
    let mut w = farm();
    let sheep = pair(&mut w, "strata:sheep");
    for (sheep, dye) in sheep.into_iter().zip(["strata:red", "strata:yellow"]) {
        let coat = color(&w, dye);
        edit(&mut w, sheep, |rearing| rearing.coat = coat);
        give(&mut w, "strata:daisy", 1);
        assert!(tend(&mut w, sheep));
    }
    wait(&mut w, 25);
    let lamb = young(&w)[0];
    assert_eq!(rearing(&w, lamb).coat, color(&w, "strata:orange"));
}

#[test]
fn a_cow_fills_one_bucket_and_needs_time() {
    let mut w = farm();
    let cow = spawn(&mut w, "strata:cow", [8.5, 64.0, 6.5]);
    give(&mut w, "strata:bucket", 2);
    assert!(tend(&mut w, cow));
    let count = |w: &World, name| {
        let id = item(w, name);
        let slots = &w
            .game
            .ecs
            .inventories
            .get(w.game.player)
            .unwrap()
            .slots
            .slots;
        (slots.iter().flatten())
            .filter(|stack| stack.item == id)
            .map(|stack| stack.count)
            .sum::<u16>()
    };
    assert_eq!(
        (count(&w, "strata:bucket"), count(&w, "strata:milk_bucket")),
        (1, 1)
    );
    assert!(!tend(&mut w, cow));
    let age = state(&w, cow).age;
    edit(&mut w, cow, |rearing| rearing.milked_until = age);
    assert!(tend(&mut w, cow));
    assert_eq!(
        (count(&w, "strata:bucket"), count(&w, "strata:milk_bucket")),
        (0, 2)
    );
}

#[test]
fn out_of_reach_nothing_happens() {
    let mut w = farm();
    let cow = spawn(&mut w, "strata:cow", [8.5, 64.0, -2.5]);
    give(&mut w, "strata:fern", 2);
    assert!(!tend(&mut w, cow));
    w.game.set_mode(GameMode::Spectator);
    place_body(&mut w, DVec3::new(8.5, 64.0, -4.0));
    click(&mut w, WorldAction::Interact(cow.net()));
    assert_eq!(left(&w), 2);
}

#[test]
fn the_client_is_told_how_it_looks() {
    let mut w = farm();
    let sheep = spawn(&mut w, "strata:sheep", [8.5, 64.0, 6.5]);
    wait(&mut w, 2);
    w.game.take_messages();
    give(&mut w, "strata:shears", 1);
    let shear = WorldAction::Interact(sheep.net());
    click(&mut w, shear);
    wait(&mut w, 2);
    let told = w.game.take_messages();
    let sheared = EntityAction::Shear;
    assert!(told.iter().any(|message| matches!(message,
        ServerMessage::EntityActed { action, .. } if *action == sheared)));
    assert!(told.iter().any(|message| matches!(message,
        ServerMessage::EntityLooks { looks, .. } if looks.coat.is_none())));
}

/// Creatures left to themselves, the player far away.
pub(in crate::game) fn ranch(mut w: World) -> World {
    w = awaken(w, [-14.5, 64.0, -14.5]);
    w.game.daylight = 1.0;
    w
}

#[test]
fn food_on_the_ground_is_enough_for_a_farm() {
    let mut w = ranch(field());
    for x in [6.5, 10.5] {
        spawn(&mut w, "strata:cow", [x, 64.0, 8.5]);
    }
    let fern = item(&w, "strata:fern");
    let stack = ItemStack::new(fern, 5, &w.game.rules);
    (w.game).spawn_drop(stack, DVec3::new(8.5, 64.2, 8.5), DVec3::ZERO);
    wait(&mut w, 400);
    assert_eq!(
        (young(&w).len(), dropped(&w, "strata:fern")),
        (1, 2),
        "a meal each"
    );
    assert!(w.game.ecs.orbs.len() == 0, "not the player's doing");
}

#[test]
fn it_follows_who_holds_its_food() {
    let mut w = awaken(field(), [8.5, 64.0, 2.5]);
    w.game.daylight = 1.0;
    let cow = spawn(&mut w, "strata:cow", [8.5, 64.0, 12.5]);
    give(&mut w, "strata:fern", 1);
    wait(&mut w, 160);
    let away = body(&w, cow).position.distance(DVec3::new(8.5, 64.0, 2.5));
    assert!(away < 4.5, "{away}");
    let game: &Game = &w.game;
    assert!(game.ecs.mobs.get(cow).is_some());
}

#[test]
fn food_lying_behind_a_heap_of_other_food_counts_too() {
    let mut w = ranch(field());
    let berries = item(&w, "strata:berries");
    for index in 0..80 {
        let at = DVec3::new(
            -14.0 + f64::from(index % 10) * 2.0,
            64.2,
            -12.0 + f64::from(index / 10) * 1.5,
        );
        let stack = ItemStack::new(berries, 64, &w.game.rules);
        w.game.spawn_drop(stack, at, DVec3::ZERO);
    }
    spawn(&mut w, "strata:cow", [6.5, 64.0, 13.5]);
    let fern = ItemStack::new(item(&w, "strata:fern"), 1, &w.game.rules);
    w.game
        .spawn_drop(fern, DVec3::new(9.5, 64.2, 13.5), DVec3::ZERO);
    wait(&mut w, 200);
    assert_eq!(dropped(&w, "strata:fern"), 0);
}
