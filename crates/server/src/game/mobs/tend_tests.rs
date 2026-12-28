//! What the hand may not do: a full bag, a dead player, a stranger's mode, and what wild
//! ones that were tended bring.

use super::raise_tests::{dropped, farm, give, item, rearing, tend};
use crate::ecs::Entity;
use crate::game::GameMode;
use crate::game::mob_tests::{spawn, state};
use crate::game::spawn_tests::land;
use crate::game::tests::{World, wait};
use strata_core::inventory::ItemStack;

fn count(w: &World, name: &str) -> u16 {
    let id = item(w, name);
    let inventory = w.game.ecs.inventories.get(w.game.player).unwrap();
    let stacks = inventory.slots.slots.iter().flatten();
    stacks.filter(|s| s.item == id).map(|s| s.count).sum()
}

#[test]
fn milk_that_finds_no_room_falls_on_the_ground() {
    let mut w = farm();
    let cow = spawn(&mut w, "strata:cow", [8.5, 64.0, 6.5]);
    give(&mut w, "strata:bucket", 2);
    let stone = item(&w, "strata:stone");
    w.game.with_inventory(|inventory, rules| {
        for slot in inventory
            .slots
            .slots
            .iter_mut()
            .filter(|slot| slot.is_none())
        {
            *slot = Some(ItemStack::new(stone, 64, rules));
        }
    });
    assert!(tend(&mut w, cow));
    let milk = "strata:milk_bucket";
    assert_eq!(count(&w, "strata:bucket"), 1);
    assert_eq!(count(&w, milk) + dropped(&w, milk), 1);
}

#[test]
fn the_dead_tend_nothing_and_adventurers_do() {
    let mut w = farm();
    let cow = spawn(&mut w, "strata:cow", [8.5, 64.0, 6.5]);
    give(&mut w, "strata:fern", 2);
    w.game.set_mode(GameMode::Adventure);
    assert!(tend(&mut w, cow));
    let sheep = spawn(&mut w, "strata:sheep", [7.5, 64.0, 6.5]);
    w.game.set_mode(GameMode::Survival);
    let player = w.game.player;
    w.game.ecs.healths.get_mut(player).unwrap().current = 0.0;
    wait(&mut w, 2);
    assert!(w.game.is_dead());
    assert!(!w.game.interact_entity(&w.loader, sheep.net()));
    assert_eq!(rearing(&w, sheep).loves_until, 0);
}

#[test]
fn tending_all_that_come_does_not_bring_others_for_ever() {
    let mut w = land(|content| {
        for (_, category) in &mut content.spawning.categories {
            category.every = if category.monsters { 0.0 } else { 0.05 };
        }
    });
    w.game.daylight = 1.0;
    w.game.set_creature_limit(20);
    let mut most = 0;
    for _ in 0..600 {
        wait(&mut w, 2);
        let all: Vec<Entity> = w.game.ecs.mobs.iter().map(|(entity, _)| entity).collect();
        for &mob in &all {
            w.game.ecs.mobs.get_mut(mob).unwrap().keep();
        }
        most = most.max(all.len());
    }
    let animals = w.content.entities.key(&"strata:cow".parse().unwrap());
    let category = w.content.spawning.category_of(animals.unwrap()).unwrap();
    let share = w.content.spawning.limit(category, 20) as usize;
    assert!(most > share, "raised ones make room for wild ones: {most}");
    assert!(most <= share * 2 + 4, "{most} for {share}");
    assert!(
        w.game
            .ecs
            .mobs
            .iter()
            .all(|(mob, _)| state(&w, mob).is_kept())
    );
}
