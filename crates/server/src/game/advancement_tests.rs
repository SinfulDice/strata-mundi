#![allow(clippy::unwrap_used)]

use super::storage_tests::{item, put, survival};
use super::tests::{World, place, wait, world_with};
use super::vitals_tests::{consume_held, give_hand, put_block};
use super::*;
use glam::DVec3;
use strata_core::advancement::{Event, SavedProgress};
use strata_core::content::{Face, RecipeId};
use strata_core::id::Identifier;
use strata_core::inventory::ItemStack;

fn id(text: &str) -> Identifier {
    text.parse().unwrap()
}

pub(super) fn made(w: &World, name: &str) -> bool {
    let key = w.content.advancements.key(&id(name)).unwrap();
    w.game.progress_state().done.contains(&key)
}

fn toasts(w: &mut World) -> Vec<Identifier> {
    (w.game.take_messages().into_iter())
        .filter_map(|m| match m {
            ServerMessage::AdvancementMade(id) => Some(id),
            _ => None,
        })
        .collect()
}

/// Every advancement made but `names`, so that theirs are waiting only for themselves.
pub(super) fn all_but(w: &mut World, names: &[&str]) {
    let done = (w.content.advancements.list.iter())
        .map(|a| a.id.clone())
        .filter(|a| !names.contains(&a.to_string().as_str()))
        .collect();
    let mut saved = w.game.saved_progress();
    saved.done = done;
    w.game.restore_progress(saved);
    w.game.take_messages();
}

fn give(w: &mut World, name: &str, count: u16) {
    let stack = ItemStack::new(item(w, name), count, &w.game.rules);
    assert!(w.game.give(stack).is_none());
}

#[test]
fn obtaining_a_log_makes_the_first_advancement_and_tells_it_once() {
    let mut w = survival();
    give(&mut w, "strata:oak_log", 1);
    let made_now = toasts(&mut w);
    assert_eq!(made_now, [id("strata:first_log")]);
    give(&mut w, "strata:birch_log", 1);
    assert!(toasts(&mut w).is_empty());
    let progress = w.game.take_messages();
    assert!(progress.is_empty(), "nothing changed: nothing sent");
}

#[test]
fn an_advancement_waits_for_its_parent() {
    let mut w = survival();
    give(&mut w, "strata:diamond", 1);
    w.game.take_messages();
    assert!(!made(&w, "strata:diamond"));
    all_but(
        &mut w,
        &[
            "strata:diamond",
            "strata:diamond_pickaxe",
            "strata:diamond_armour",
        ],
    );
    assert!(
        made(&w, "strata:diamond"),
        "met before, made once its parent is"
    );
}

#[test]
fn a_diamond_picked_up_into_an_ore_pouch_counts() {
    let mut w = survival();
    all_but(
        &mut w,
        &[
            "strata:diamond",
            "strata:diamond_pickaxe",
            "strata:diamond_armour",
        ],
    );
    put(&mut w, 4, "strata:ore_pouch", 1);
    w.game.take_messages();
    let diamond = ItemStack::new(item(&w, "strata:diamond"), 1, &w.game.rules);
    w.game
        .spawn_drop(diamond, DVec3::new(8.5, 64.2, 8.5), DVec3::ZERO);
    wait(&mut w, 2);
    let diamond = item(&w, "strata:diamond");
    assert_eq!(w.game.inventory().slots.count(diamond), 0, "in the pouch");
    w.game.take_messages();
    assert!(made(&w, "strata:diamond"));
}

#[test]
fn a_new_recipe_is_made_even_when_every_recipe_is_known() {
    let mut w = survival();
    w.game.set_recipe_discovery(false);
    all_but(&mut w, &["strata:recipe"]);
    assert!(w.game.learn_recipes(&[RecipeId(0)]).is_empty());
    assert_eq!(toasts(&mut w), [id("strata:recipe")]);
}

#[test]
fn a_reward_is_given_once() {
    let mut w = survival();
    all_but(&mut w, &["strata:workbench"]);
    let table = item(&w, "strata:crafting_table");
    let before = w.game.experience(w.game.player).points;
    w.game.progress(Event::Crafted(table));
    w.game.progress(Event::Crafted(table));
    assert_eq!(w.game.experience(w.game.player).points, before + 5);
    assert_eq!(toasts(&mut w), [id("strata:workbench")]);
}

#[test]
fn creative_and_the_game_rule_record_nothing() {
    let mut w = survival();
    w.game.set_mode(GameMode::Creative);
    give(&mut w, "strata:oak_log", 1);
    assert!(toasts(&mut w).is_empty());
    w.game.set_advancements(false);
    w.game.set_mode(GameMode::Survival);
    give(&mut w, "strata:oak_log", 1);
    assert!(toasts(&mut w).is_empty());
    w.game.set_advancements(true);
    assert_eq!(
        toasts(&mut w),
        [id("strata:first_log")],
        "what is held counts once recording again"
    );
}

#[test]
fn a_mode_change_tells_the_client_and_looks_at_the_inventory() {
    let mut w = survival();
    w.game.set_mode(GameMode::Creative);
    give(&mut w, "strata:oak_log", 1);
    let recording = |w: &mut World| {
        (w.game.take_messages().into_iter())
            .rev()
            .find_map(|m| match m {
                ServerMessage::Progress(view) => Some(view.recording),
                _ => None,
            })
    };
    assert_eq!(recording(&mut w), Some(false));
    w.game.set_mode(GameMode::Survival);
    assert!(made(&w, "strata:first_log"));
    assert_eq!(recording(&mut w), Some(true));
}

#[test]
fn rewarded_items_meet_criteria_at_once() {
    let mut w = world_with(|content| {
        let cobblestone = content.items.key(&id("strata:cobblestone")).unwrap();
        let first = content.advancements.key(&id("strata:first_log")).unwrap();
        content.advancements.list[first].reward.items = vec![(cobblestone, 1)];
    });
    w.game.set_mode(GameMode::Survival);
    all_but(&mut w, &["strata:first_log", "strata:cobblestone"]);
    give(&mut w, "strata:oak_log", 1);
    assert_eq!(
        toasts(&mut w),
        [id("strata:first_log"), id("strata:cobblestone")]
    );
}

#[test]
fn actions_in_the_world_meet_their_criteria() {
    let mut w = survival();
    all_but(
        &mut w,
        &[
            "strata:chest",
            "strata:eat",
            "strata:deep",
            "strata:campfire_meal",
        ],
    );
    let chest = super::tests::block(&w.content, "strata:chest");
    place(&mut w, BlockPos::new(10, 63, 8), Face::Up, chest);
    assert!(made(&w, "strata:chest"));
    let needs = w.game.ecs.needs.get_mut(w.game.player).unwrap();
    (needs.food, needs.thirst) = (10.0, 0.0);
    give_hand(&mut w, "strata:water_bottle", 1);
    consume_held(&mut w);
    let bottle = item(&w, "strata:water_bottle");
    assert_eq!(w.game.inventory().slots.count(bottle), 0, "drunk");
    assert!(!made(&w, "strata:eat"), "a drink is no snack");
    give_hand(&mut w, "strata:apple", 2);
    consume_held(&mut w);
    assert!(made(&w, "strata:eat"));
    assert!(made(&w, "strata:deep"), "the player stands at 64");
    let fire = BlockPos::new(8, 64, 5);
    put_block(&mut w, fire, "strata:campfire");
    w.game.use_block(&mut w.loader, fire, [8; 3]);
    wait(&mut w, 800);
    assert!(made(&w, "strata:campfire_meal"));
}

#[test]
fn progress_is_saved_and_older_worlds_start_empty() {
    let mut w = survival();
    give(&mut w, "strata:oak_log", 1);
    w.game.take_messages();
    let saved = w.game.saved_progress();
    assert_eq!(saved.done, [id("strata:first_log")]);
    let mut other = survival();
    other.game.restore_progress(saved.clone());
    assert!(made(&other, "strata:first_log"));
    assert_eq!(other.game.saved_progress(), saved);
    let mut fresh = survival();
    fresh.game.restore_progress(SavedProgress::default());
    assert!(fresh.game.progress_state().done.is_empty());
}

#[test]
fn an_older_world_counts_what_its_statistics_say_was_crafted_placed_or_mined() {
    let mut w = survival();
    let mut stats = strata_core::stats::Statistics::default();
    let stat = |name: &str| id(&format!("strata:{name}"));
    stats.add_for(&stat("crafted"), &id("strata:crafting_table"), 1);
    stats.add_for(&stat("placed"), &id("strata:chest"), 1);
    stats.add_for(&stat("mined"), &id("strata:stone"), 3);
    w.game.set_statistics(stats);
    all_but(
        &mut w,
        &["strata:workbench", "strata:chest", "strata:cobblestone"],
    );
    assert!(made(&w, "strata:workbench"), "crafted before");
    assert!(made(&w, "strata:chest"), "placed before");
    assert!(
        !made(&w, "strata:cobblestone"),
        "mined stone is no cobblestone held"
    );
}

#[test]
fn loading_tells_the_restored_progress_once() {
    let mut w = survival();
    give(&mut w, "strata:oak_log", 1);
    w.game.take_messages();
    let saved = w.game.saved_progress();
    let mut other = survival();
    other.game.send_progress();
    other.game.take_messages();
    other.game.set_advancements(true);
    other.game.restore_progress(saved);
    let views: Vec<_> = (other.game.take_messages().into_iter())
        .filter_map(|m| match m {
            ServerMessage::Progress(view) => Some(view),
            _ => None,
        })
        .collect();
    assert_eq!(views.len(), 1);
    assert_eq!(views[0].done, [id("strata:first_log")]);
}

#[test]
fn ticks_without_events_look_at_few_criteria() {
    let mut w = survival();
    wait(&mut w, 1);
    let start = w.game.progress_state().checks;
    give(&mut w, "strata:stick", 1);
    w.game.take_messages();
    let obtain_checks = w.game.progress_state().checks - start;
    assert!(obtain_checks > 0, "the inventory changed: looked at once");
    let before = w.game.progress_state().checks;
    wait(&mut w, 200);
    let periodic = w.game.progress_state().checks - before;
    assert!(
        periodic <= 10 * 6,
        "once a second, a few criteria: {periodic}"
    );
    w.game.set_advancements(false);
    let before = w.game.progress_state().checks;
    wait(&mut w, 200);
    assert_eq!(w.game.progress_state().checks, before);
}
