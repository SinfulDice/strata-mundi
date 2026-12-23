#![allow(clippy::unwrap_used)]

use super::bag_tests::{fill, slot, total, worn};
use super::storage_tests::{click, put, survival};
use super::tests::World;
use super::vitals_tests::{give_hand, health, place_body};
use super::*;
use strata_core::experience::Experience;
use strata_core::inventory::{ACCESSORIES, ARMOR, BACK, Click, SlotRef};
use strata_core::physics::MoveInput;
use strata_core::survival::{DeathItems, engine};
use strata_protocol::{ActionId, ServerMessage, WorldAction};

/// A player carrying something in every kind of slot: hotbar, main, armour, accessory,
/// a backpack holding stone, a stack on the cursor and one in the crafting grid.
pub(super) fn loaded() -> World {
    let mut w = survival();
    worn(&mut w, "strata:leather_backpack");
    fill(&mut w, BACK, "strata:stone", 40);
    w.game.close_window(&w.loader);
    put(&mut w, 0, "strata:dirt", 12);
    put(&mut w, 20, "strata:gravel", 7);
    put(&mut w, ARMOR.start, "strata:diamond_plate_helmet", 1);
    put(&mut w, ACCESSORIES.start, "strata:ring_of_vitality", 1);
    put(&mut w, 5, "strata:sand", 3);
    click(&mut w, SlotRef::player(5), Click::Primary);
    put(&mut w, 6, "strata:oak_planks", 2);
    click(&mut w, SlotRef::player(6), Click::Primary);
    w.game
        .set_experience(w.game.player, Experience { points: 160 });
    w
}

pub(super) const NAMES: [&str; 7] = [
    "strata:dirt",
    "strata:gravel",
    "strata:diamond_plate_helmet",
    "strata:ring_of_vitality",
    "strata:sand",
    "strata:oak_planks",
    "strata:stone",
];

pub(super) fn totals(w: &World) -> Vec<u32> {
    NAMES.iter().map(|name| total(w, name)).collect()
}

pub(super) fn kill(w: &mut World) {
    w.game.hurt(w.game.player, &engine("fall"), 1000.0);
    w.game.tick(&mut w.loader);
}

pub(super) fn died(w: &mut World) -> Option<strata_protocol::DeathView> {
    w.game
        .take_messages()
        .into_iter()
        .find_map(|message| match message {
            ServerMessage::Died(view) => Some(*view),
            _ => None,
        })
}

fn orb_points(w: &World) -> u32 {
    w.game.ecs.orbs.iter().map(|(_, orb)| orb.points).sum()
}

#[test]
fn death_drops_every_slot_without_loss_nor_copy_and_the_bag_whole() {
    let mut w = loaded();
    // The cursor and the grid hold something when death comes.
    assert!(w.game.inventory().cursor.is_some());
    let before = totals(&w);
    kill(&mut w);
    let view = died(&mut w).unwrap();
    assert_eq!(view.message.split('-').nth(2), Some("fall"));
    assert_eq!(view.score, 160);
    assert_eq!(totals(&w), before);
    let inventory = w.game.inventory();
    assert!(inventory.slots.slots.iter().all(Option::is_none));
    assert!(inventory.cursor.is_none());
    let bag = (w.game.ecs.drops.iter())
        .find(|(_, d)| w.game.rules.bags.is_bag(d.stack.item))
        .map(|(_, d)| d.stack.clone())
        .unwrap();
    let inside = super::bag_tests::contents(&w, &bag);
    assert_eq!(inside.stacks().map(|s| u32::from(s.count)).sum::<u32>(), 40);
    assert!(w.game.is_dead());
}

#[test]
fn death_leaves_experience_as_orbs_that_wait_before_being_taken() {
    let mut w = loaded();
    let level = w
        .game
        .experience(w.game.player)
        .level(&w.game.rules.experience);
    kill(&mut w);
    let expected = (level * w.game.rules.experience.death.per_level)
        .min(w.game.rules.experience.death.max)
        .min(160);
    assert_eq!(orb_points(&w), expected);
    assert_eq!(w.game.experience(w.game.player).points, 0);
    assert!(w.game.ecs.orbs.iter().all(|(_, orb)| orb.pickup_delay > 0));
}

#[test]
fn keep_inventory_keeps_everything_and_the_experience() {
    let mut w = loaded();
    w.game.set_death_items(DeathItems::Keep);
    let before = totals(&w);
    kill(&mut w);
    assert_eq!(totals(&w), before);
    assert_eq!(w.game.ecs.drops.len(), 0);
    assert_eq!(w.game.experience(w.game.player).points, 160);
    assert_eq!(slot(&w, ARMOR.start).unwrap().count, 1);
    assert!(slot(&w, BACK).is_some());
}

#[test]
fn the_dead_neither_move_nor_act_until_they_respawn_with_full_gauges() {
    let mut w = survival();
    w.game.set_spawn(DVec3::new(2.5, 64.0, 2.5));
    give_hand(&mut w, "strata:stone", 5);
    place_body(&mut w, DVec3::new(8.5, 64.0, 8.5));
    kill(&mut w);
    assert!(w.game.is_dead());
    let at = w.game.player_body().unwrap().position;
    let walk = MoveInput {
        wish: [0.0, 1.0],
        ..MoveInput::default()
    };
    for _ in 0..10 {
        let sequence = w.game.last_sequence() + 1;
        w.game.queue_input(sequence, walk);
        w.game.tick(&mut w.loader);
    }
    let moved = w.game.player_body().unwrap().position;
    assert!((moved.x - at.x).abs() < 1e-9 && (moved.z - at.z).abs() < 1e-9);
    let action = WorldAction::Break {
        pos: BlockPos::new(8, 63, 8),
    };
    assert!(
        w.game
            .request_action(&mut w.loader, ActionId(1), action)
            .is_empty()
    );
    assert!(w.game.respawn(&w.loader));
    assert!(!w.game.is_dead());
    assert_eq!(health(&w), 20.0);
    let body = w.game.player_body().unwrap();
    assert_eq!(body.position, DVec3::new(2.5, 64.0, 2.5));
    assert!(w.game.take_messages().contains(&ServerMessage::Respawned));
    assert!(!w.game.respawn(&w.loader));
}

#[test]
fn belongings_dropped_at_death_are_all_taken_back_after_coming_back() {
    let mut w = loaded();
    w.game.set_spawn(DVec3::new(1.5, 64.0, 1.5));
    let before = totals(&w);
    kill(&mut w);
    assert!(w.game.respawn(&w.loader));
    super::tests::wait(&mut w, 60);
    assert!(
        w.game.inventory().slots.slots.iter().all(Option::is_none),
        "too far away yet"
    );
    // Walks back to where the body fell (yaw 0: right is +x, backward is +z).
    for wish in [[1.0, 0.0], [0.0, -1.0]] {
        super::vitals_tests::walk(
            &mut w,
            MoveInput {
                wish,
                ..MoveInput::default()
            },
            33,
        );
    }
    super::vitals_tests::walk(&mut w, MoveInput::default(), 40);
    let left: Vec<_> = (w.game.ecs.drops.iter())
        .map(|(_, d)| (d.stack.item, d.body.position))
        .collect();
    assert!(left.is_empty(), "still on the ground: {left:?}");
    assert_eq!(totals(&w), before, "each item once");
    assert!(w.game.experience(w.game.player).points > 0, "and the orbs");
}

#[test]
fn hardcore_has_no_coming_back() {
    let mut w = survival();
    w.game.set_hardcore(true);
    let fell_at = w.game.player_body().unwrap().position;
    kill(&mut w);
    assert!(died(&mut w).unwrap().hardcore);
    assert!(w.game.respawn(&w.loader), "watching instead");
    assert!(!w.game.is_dead());
    assert!(w.game.is_locked());
    assert_eq!(w.game.mode(), strata_protocol::GameMode::Spectator);
    assert_eq!(w.game.player_body().unwrap().position, fell_at);
    assert!(!w.game.set_mode(strata_protocol::GameMode::Survival));
    assert_eq!(w.game.mode(), strata_protocol::GameMode::Spectator);
}

#[test]
fn falling_out_of_the_world_kills_with_its_own_message() {
    let mut w = survival();
    place_body(&mut w, DVec3::new(8.5, -40.0, 8.5));
    for _ in 0..40 {
        w.game.tick(&mut w.loader);
        if w.game.is_dead() {
            break;
        }
    }
    let view = died(&mut w).unwrap();
    assert!(
        view.message.starts_with("death-strata-void-"),
        "{}",
        view.message
    );
    assert_eq!(view.cause, Some(engine("void")));
}

#[test]
fn creative_players_never_die() {
    let mut w = super::tests::world();
    kill(&mut w);
    assert!(!w.game.is_dead());
}

#[test]
fn the_dead_pick_nothing_up_even_after_a_reload_on_the_death_screen() {
    let mut w = loaded();
    let before = totals(&w);
    kill(&mut w);
    let drops = w.game.ecs.drops.len();
    let orbs = orb_points(&w);
    super::tests::wait(&mut w, 100);
    assert!(w.game.inventory().slots.slots.iter().all(Option::is_none));
    assert_eq!((w.game.ecs.drops.len(), orb_points(&w)), (drops, orbs));
    assert_eq!(w.game.experience(w.game.player).points, 0);
    assert_eq!(totals(&w), before);
    // Reloaded on the death screen: full health from the save, still dead.
    let death = w.game.death().cloned().unwrap();
    w.game.ecs.healths.get_mut(w.game.player).unwrap().current = 20.0;
    w.game.restore_death(death);
    super::tests::wait(&mut w, 100);
    assert!(w.game.inventory().slots.slots.iter().all(Option::is_none));
    assert_eq!(w.game.ecs.drops.len(), drops);
}
