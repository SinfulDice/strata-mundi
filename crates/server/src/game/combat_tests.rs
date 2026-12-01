#![allow(clippy::unwrap_used)]

use super::storage_tests::{item, put, survival};
use super::tests::{World, wait};
use super::vitals_tests::{id, needs, put_block};
use super::*;
use crate::ecs::Entity;
use strata_core::content::Face;
use strata_core::inventory::ARMOR;
use strata_core::survival::engine;
use strata_protocol::{NetEntity, ServerMessage, StrikeView};

/// Two blocks north of the player, who looks north.
const DUMMY_AT: DVec3 = DVec3::new(8.5, 64.0, 6.5);

pub(super) fn dummy(w: &mut World) -> Entity {
    let kind = w
        .content
        .entities
        .key(&id("strata:training_dummy"))
        .unwrap();
    let dummy = w.game.spawn_dummy(kind, DUMMY_AT, 0.0).unwrap();
    w.game.take_messages();
    dummy
}

pub(super) fn strike(w: &mut World, target: Entity) -> Option<StrikeView> {
    w.game.attack_entity(&w.loader, NetEntity(target.to_bits()));
    w.game
        .take_messages()
        .into_iter()
        .find_map(|message| match message {
            ServerMessage::Struck(view) => Some(view),
            _ => None,
        })
}

fn sword() -> World {
    let mut w = survival();
    put(&mut w, 0, "strata:diamond_sword", 1);
    w
}

fn full_damage(w: &World) -> f32 {
    let sword = w
        .content
        .items
        .get(item(w, "strata:diamond_sword"))
        .unwrap();
    sword.gear.weapon.unwrap().damage
}

fn held_durability(w: &World) -> Option<u16> {
    w.game.inventory().selected_stack()?.durability
}

#[test]
fn a_full_charge_deals_the_weapon_damage_and_a_hasty_blow_less() {
    let mut w = sword();
    let target = dummy(&mut w);
    let first = strike(&mut w, target).unwrap();
    assert!((first.amount - full_damage(&w)).abs() < 1e-4, "{first:?}");
    assert!(!first.critical);
    // Past the invulnerability, before the sword (1.6 per second) has recharged.
    wait(&mut w, 11);
    let hasty = strike(&mut w, target).unwrap();
    let share = 0.2 + 0.8 * (11.0_f32 / 12.5).powi(2);
    assert!(
        (hasty.amount - full_damage(&w) * share).abs() < 1e-3,
        "{hasty:?}"
    );
    assert!((hasty.total - first.amount - hasty.amount).abs() < 1e-3);
}

#[test]
fn a_fist_deals_little_and_a_tool_wears_twice() {
    let mut w = survival();
    let target = dummy(&mut w);
    let blow = strike(&mut w, target).unwrap();
    assert!((blow.amount - 1.0).abs() < 1e-4);
    wait(&mut w, 20);
    put(&mut w, 0, "strata:iron_pickaxe", 1);
    let before = held_durability(&w).unwrap();
    strike(&mut w, target).unwrap();
    assert_eq!(held_durability(&w), Some(before - 2));
}

#[test]
fn blows_wear_the_weapon_and_cost_stamina() {
    let mut w = sword();
    let target = dummy(&mut w);
    let before = held_durability(&w).unwrap();
    let stamina = needs(&mut w).stamina;
    strike(&mut w, target).unwrap();
    assert_eq!(held_durability(&w), Some(before - 1));
    wait(&mut w, 1);
    assert!(needs(&mut w).stamina <= stamina - 8.0 + 1e-3);
}

#[test]
fn a_blow_while_falling_is_critical() {
    let mut w = sword();
    let target = dummy(&mut w);
    let body = w.game.ecs.bodies.get_mut(w.game.player).unwrap();
    body.on_ground = false;
    body.velocity.y = -0.3;
    let blow = strike(&mut w, target).unwrap();
    assert!(blow.critical);
    assert!((blow.amount - full_damage(&w) * 1.5).abs() < 1e-3);
}

#[test]
fn knockback_pushes_the_target_away() {
    let mut w = sword();
    let target = dummy(&mut w);
    strike(&mut w, target).unwrap();
    wait(&mut w, 10);
    let at = w.game.ecs.dummies.get(target).unwrap().body.position;
    assert!(at.z < DUMMY_AT.z - 0.01, "{at}");
}

#[test]
fn a_dummy_never_dies_and_is_whole_again_once_left_alone() {
    let mut w = sword();
    let target = dummy(&mut w);
    let max = w.game.ecs.healths.get(target).unwrap().max;
    w.game.hurt(target, &engine("attack"), max * 3.0);
    assert_eq!(w.game.ecs.healths.get(target).unwrap().current, 0.0);
    strike(&mut w, target);
    assert!(w.game.ecs.healths.get(target).unwrap().current >= 1.0);
    wait(&mut w, 101);
    assert_eq!(w.game.ecs.healths.get(target).unwrap().current, max);
    assert_eq!(w.game.ecs.dummies.get(target).unwrap().dealt, 0.0);
}

#[test]
fn walls_and_distance_stop_blows() {
    let mut w = sword();
    let target = dummy(&mut w);
    put_block(&mut w, BlockPos::new(8, 65, 7), "strata:stone");
    assert!(strike(&mut w, target).is_none());
    w.loader.set_block(BlockPos::new(8, 65, 7), BlockId::AIR);
    w.game.ecs.dummies.get_mut(target).unwrap().body.position = DVec3::new(8.5, 64.0, 2.5);
    wait(&mut w, 3);
    assert!(strike(&mut w, target).is_none());
}

#[test]
fn sneaking_takes_a_dummy_down_and_gives_it_back() {
    let mut w = survival();
    let target = dummy(&mut w);
    w.game.ecs.controls.get_mut(w.game.player).unwrap().sneaking = true;
    assert!(strike(&mut w, target).is_none());
    assert!(w.game.ecs.dummies.get(target).is_none());
    let dummy_item = item(&w, "strata:training_dummy");
    assert!(
        w.game
            .ecs
            .drops
            .iter()
            .any(|(_, d)| d.stack.item == dummy_item)
    );
}

#[test]
fn a_dummy_item_puts_one_down_facing_the_player() {
    let mut w = survival();
    put(&mut w, 0, "strata:training_dummy", 2);
    let dummy_item = item(&w, "strata:training_dummy");
    w.game
        .use_item(&mut w.loader, dummy_item, BlockPos::new(8, 63, 6), Face::Up);
    let (_, placed) = w.game.ecs.dummies.iter().next().unwrap();
    assert_eq!(placed.body.position, DVec3::new(8.5, 64.0, 6.5));
    assert_eq!(w.game.inventory().selected_stack().unwrap().count, 1);
    assert_eq!(w.game.saved_dummies().len(), 1);
}

#[test]
fn hits_that_armour_lessens_wear_it() {
    let mut w = survival();
    put(&mut w, ARMOR.start, "strata:diamond_plate_helmet", 1);
    let worn = |w: &World| {
        w.game
            .inventory()
            .slots
            .get(ARMOR.start)
            .unwrap()
            .durability
    };
    let before = worn(&w).unwrap();
    w.game.hurt(w.game.player, &engine("attack"), 9.0);
    assert_eq!(worn(&w), Some(before - 2));
    wait(&mut w, 20);
    w.game.hurt(w.game.player, &engine("starvation"), 1.0);
    assert_eq!(worn(&w), Some(before - 2));
}

#[test]
fn no_critical_hit_in_water() {
    let mut w = sword();
    let target = dummy(&mut w);
    put_block(&mut w, BlockPos::new(8, 64, 8), "strata:water");
    let body = w.game.ecs.bodies.get_mut(w.game.player).unwrap();
    body.on_ground = false;
    body.velocity.y = -0.1;
    assert!(!strike(&mut w, target).unwrap().critical);
}

#[test]
fn a_blow_held_back_neither_pushes_nor_wears() {
    let mut w = sword();
    let target = dummy(&mut w);
    let before = held_durability(&w).unwrap();
    strike(&mut w, target).unwrap();
    wait(&mut w, 3);
    let at = w.game.ecs.dummies.get(target).unwrap().body.velocity;
    let held = strike(&mut w, target).unwrap();
    assert_eq!(held.amount, 0.0, "still invulnerable");
    assert_eq!(held_durability(&w), Some(before - 1));
    assert_eq!(w.game.ecs.dummies.get(target).unwrap().body.velocity, at);
}

#[test]
fn another_hotbar_slot_starts_the_recharge_over() {
    let mut w = sword();
    let target = dummy(&mut w);
    wait(&mut w, 40);
    super::storage_tests::request(&mut w, strata_protocol::InventoryRequest::Select(0));
    wait(&mut w, 6);
    let blow = strike(&mut w, target).unwrap();
    assert!(blow.amount < full_damage(&w) * 0.6, "{blow:?}");
}
