#![allow(clippy::unwrap_used)]

use super::storage_tests::{item, survival};
use super::tests::{World, wait};
use super::*;
use strata_core::advancement::{Event, SavedProgress};
use strata_core::content::RecipeId;
use strata_core::inventory::ItemStack;

fn recipe(w: &World, name: &str) -> RecipeId {
    w.content.recipes.key(&name.parse().unwrap()).unwrap()
}

fn learnt(w: &World, name: &str) -> bool {
    w.game.known_recipes().contains(&recipe(w, name))
}

fn give(w: &mut World, name: &str) {
    let stack = ItemStack::new(item(w, name), 1, &w.game.rules);
    assert!(w.game.give(stack).is_none());
}

/// All made but `left`, with only the starting recipes: a world from before the rewards.
fn older_world(w: &mut World, left: &[&str]) {
    let done = (w.content.advancements.list.iter())
        .map(|a| a.id.clone())
        .filter(|a| !left.contains(&a.to_string().as_str()))
        .collect();
    w.game.set_known_recipes(Default::default());
    w.game.restore_progress(SavedProgress {
        done,
        ..SavedProgress::default()
    });
}

fn notices(messages: &[ServerMessage]) -> Vec<String> {
    (messages.iter())
        .filter_map(|m| match m {
            ServerMessage::Notice(notice) => Some(notice.key.clone()),
            _ => None,
        })
        .collect()
}

fn made_anything(messages: &[ServerMessage]) -> bool {
    (messages.iter()).any(|m| matches!(m, ServerMessage::AdvancementMade(_)))
}

#[test]
fn an_older_world_learns_the_recipes_of_what_it_made_without_a_word() {
    let mut w = survival();
    w.game.take_messages();
    let before = w.game.experience(w.game.player).points;
    older_world(&mut w, &["strata:gold"]);
    assert!(learnt(&w, "strata:anvil"), "the iron was smelted before");
    assert!(!learnt(&w, "strata:gold_furnace_kit"), "no gold yet");
    assert_eq!(w.game.experience(w.game.player).points, before);
    let messages = w.game.take_messages();
    assert!(notices(&messages).is_empty() && !made_anything(&messages));
    let told = (messages.iter())
        .any(|m| matches!(m, ServerMessage::Recipes { known, .. } if known.contains(&recipe(&w, "strata:anvil"))));
    assert!(told, "the client gets the new list");
}

#[test]
fn recipes_rewarded_while_all_were_known_stay_known() {
    let mut w = survival();
    older_world(&mut w, &["strata:copper"]);
    w.game.set_recipe_discovery(false);
    w.game.take_messages();
    give(&mut w, "strata:copper_ingot");
    let messages = w.game.take_messages();
    assert!(made_anything(&messages));
    assert!(notices(&messages).is_empty(), "nothing new to the player");
    w.game.set_recipe_discovery(true);
    assert!(learnt(&w, "strata:jeweller"));
}

#[test]
fn without_the_tree_the_recipes_are_still_taught() {
    let mut w = survival();
    w.game.set_advancements(false);
    w.game.take_messages();
    let before = w.game.experience(w.game.player).points;
    give(&mut w, "strata:oak_log");
    for name in ["strata:oak_planks", "strata:crafting_table"] {
        let made = item(&w, name);
        w.game.progress(Event::Crafted(made));
    }
    for name in ["wooden_pickaxe", "cobblestone", "stone_pickaxe"] {
        give(&mut w, &format!("strata:{name}"));
    }
    let furnace = item(&w, "strata:furnace");
    w.game.progress(Event::Placed(furnace));
    assert!(!learnt(&w, "strata:anvil"), "no iron yet");
    give(&mut w, "strata:iron_ingot");
    let messages = w.game.take_messages();
    assert!(learnt(&w, "strata:anvil"));
    assert!(!made_anything(&messages));
    assert_eq!(w.game.experience(w.game.player).points, before);
    assert!(w.game.saved_progress().done.is_empty());
}

#[test]
fn a_reward_of_recipes_is_told_in_one_notice() {
    let mut w = survival();
    older_world(&mut w, &["strata:iron"]);
    w.game.take_messages();
    give(&mut w, "strata:iron_ingot");
    let messages = w.game.take_messages();
    assert_eq!(notices(&messages), ["knowledge-page-learned"]);
    wait(&mut w, 40);
    assert!(notices(&w.game.take_messages()).is_empty(), "told once");
}
