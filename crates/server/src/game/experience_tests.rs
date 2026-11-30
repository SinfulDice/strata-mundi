#![allow(clippy::unwrap_used)]

use super::anvil_tests::{RESULT, at_anvil, click, item, request, stack, upgrade_index};
use super::tests::{World, block, hold, mine, wait, world};
use super::*;
use strata_core::cooking::{FURNACE_OUTPUT, FurnaceState};
use strata_core::experience::XpCost;
use strata_core::inventory::{Click, SlotRef};
use strata_core::physics::ItemBody;
use strata_protocol::InventoryRequest;

/// Far enough from the player (eyes at 8.5, 65.6, 8.5) not to fly to them.
const FAR: DVec3 = DVec3::new(1.0, 64.0, 1.0);

fn survival() -> World {
    let mut w = world();
    w.game.set_mode(GameMode::Survival);
    w.game.take_messages();
    w
}

fn orb_points(w: &World) -> Vec<u32> {
    let mut points: Vec<u32> = w.game.ecs.orbs.iter().map(|(_, o)| o.points).collect();
    points.sort_unstable();
    points
}

fn lay_orbs(w: &mut World, orbs: &[(u32, DVec3)]) {
    let bodies = orbs
        .iter()
        .map(|&(points, at)| (points, ItemBody::at(at, DVec3::ZERO), 0));
    w.game.restore_orbs(bodies.collect());
}

#[test]
fn diamond_ore_leaves_orbs_that_fly_to_the_player() {
    let mut w = survival();
    let ore = BlockPos::new(9, 63, 8);
    assert!(
        w.loader
            .set_block(ore, block(&w.content, "strata:diamond_ore"))
    );
    let pickaxe = item(&w, "strata:iron_pickaxe");
    hold(&mut w, Some(pickaxe));
    assert!(!mine(&mut w, ore).is_empty());
    let left: u32 = orb_points(&w).iter().sum::<u32>() + w.game.experience().points;
    assert!((3..=7).contains(&left), "{left}");
    wait(&mut w, 40);
    assert!((w.game.ecs.orbs.len() == 0), "taken");
    assert_eq!(w.game.experience().points, left);
}

#[test]
fn no_orb_without_the_right_tool_or_in_creative() {
    let mut w = survival();
    let ore = BlockPos::new(9, 63, 8);
    assert!(
        w.loader
            .set_block(ore, block(&w.content, "strata:diamond_ore"))
    );
    let pickaxe = item(&w, "strata:stone_pickaxe");
    hold(&mut w, Some(pickaxe));
    assert!(!mine(&mut w, ore).is_empty());
    wait(&mut w, 40);
    assert_eq!(
        w.game.experience().points,
        0,
        "a stone pickaxe harvests nothing"
    );
    let mut w = world();
    let coal = BlockPos::new(9, 63, 8);
    assert!(
        w.loader
            .set_block(coal, block(&w.content, "strata:diamond_ore"))
    );
    assert!(!w.game.break_block(&mut w.loader, coal).is_empty());
    assert!((w.game.ecs.orbs.len() == 0), "creative");
}

#[test]
fn orbs_fly_only_to_a_player_close_enough() {
    let mut w = survival();
    let near = DVec3::new(4.5, 64.0, 8.5);
    lay_orbs(&mut w, &[(1, near), (1, FAR)]);
    wait(&mut w, 1);
    let mut xs: Vec<f64> = w
        .game
        .ecs
        .orbs
        .iter()
        .map(|(_, o)| o.body.position.x)
        .collect();
    xs.sort_by(f64::total_cmp);
    assert_eq!(xs[0], FAR.x, "too far: stays");
    assert!(xs[1] > near.x, "drawn towards the player");
}

#[test]
fn orbs_close_together_join() {
    let mut w = survival();
    let beside = FAR + DVec3::new(0.5, 0.0, 0.0);
    let away = DVec3::new(14.5, 64.0, 1.0);
    lay_orbs(&mut w, &[(3, FAR), (7, beside), (1, away)]);
    wait(&mut w, 20);
    assert_eq!(orb_points(&w), vec![1, 10]);
}

#[test]
fn orbs_expire_and_stay_within_the_limit() {
    let mut w = survival();
    let (_, def) = w.game.rules.xp_orb_entity().unwrap();
    let lifetime = def.lifetime * 20;
    let old = ItemBody::at(FAR, DVec3::ZERO);
    w.game.restore_orbs(vec![(5, old, lifetime - 1)]);
    wait(&mut w, 1);
    assert!((w.game.ecs.orbs.len() == 0), "expired");
    let many: Vec<(u32, DVec3)> = (0..def.max_count + 20)
        .map(|i| (1, FAR + DVec3::X * f64::from(i % 10) * 0.01))
        .collect();
    lay_orbs(&mut w, &many);
    assert_eq!(w.game.ecs.orbs.len(), def.max_count as usize);
    let total: u32 = orb_points(&w).iter().sum();
    assert_eq!(total, def.max_count + 20, "the extra points join an orb");
}

#[test]
fn taking_cooked_iron_gives_the_furnace_experience() {
    let mut w = survival();
    let spot = BlockPos::new(10, 64, 10);
    assert!(
        w.loader
            .set_block(spot, block(&w.content, "strata:furnace"))
    );
    assert!(w.game.open_block(&w.loader, spot));
    let ingots = stack(&w, "strata:iron_ingot", 3);
    let entity = w.game.block_entities.get_mut(&spot).unwrap();
    entity.container.slots[FURNACE_OUTPUT] = Some(ingots);
    entity.furnace = Some(FurnaceState {
        experience: 2.1,
        ..FurnaceState::default()
    });
    let output = SlotRef::open(FURNACE_OUTPUT);
    click(&mut w, output, Click::Secondary);
    let half = w.game.experience().points;
    assert!((1..=2).contains(&half), "two thirds of 2.1: {half}");
    click(&mut w, SlotRef::player(20), Click::Primary);
    click(&mut w, output, Click::Primary);
    let all = w.game.experience().points;
    assert!((1..=3).contains(&all), "2.1 in all: {all}");
    let state = w.game.block_entities[&spot].furnace.clone().unwrap();
    assert_eq!(state.experience, 0.0);
}

#[test]
fn a_broken_furnace_leaves_its_experience() {
    let mut w = survival();
    let spot = BlockPos::new(10, 64, 10);
    assert!(
        w.loader
            .set_block(spot, block(&w.content, "strata:furnace"))
    );
    assert!(w.game.open_block(&w.loader, spot));
    let entity = w.game.block_entities.get_mut(&spot).unwrap();
    entity.furnace = Some(FurnaceState {
        experience: 9.0,
        ..FurnaceState::default()
    });
    let pickaxe = item(&w, "strata:iron_pickaxe");
    hold(&mut w, Some(pickaxe));
    assert!(!mine(&mut w, spot).is_empty());
    let left: u32 = orb_points(&w).iter().sum::<u32>() + w.game.experience().points;
    assert_eq!(left, 9);
}

#[test]
fn the_anvil_takes_levels_and_refuses_without_them() {
    let w = world();
    let sword = stack(&w, "strata:iron_sword", 1);
    let copper = stack(&w, "strata:copper_ingot", 2);
    let mut w = at_anvil(sword, Some(copper));
    let sharpening = upgrade_index(&w, "strata:sharpening");
    request(&mut w, InventoryRequest::ChooseUpgrade(Some(sharpening)));
    let rules = std::sync::Arc::clone(&w.game.rules.experience);
    let mut poor = w.game.experience();
    poor.set_level(1, 0.5, &rules);
    w.game.set_experience(poor);
    w.game.take_messages();
    click(&mut w, RESULT, Click::Primary);
    let messages = w.game.take_messages();
    let refused = messages.iter().any(
        |m| matches!(m, ServerMessage::Feedback(f) if f.key == "feedback-anvil-too-expensive"),
    );
    assert!(refused, "a message says why");
    assert_eq!(w.game.experience(), poor, "nothing paid");
    assert!(w.game.inventory().cursor.is_none(), "nothing taken");
    w.game.grant_xp(30);
    let level = w.game.experience().level(&rules);
    click(&mut w, RESULT, Click::Primary);
    assert!(w.game.inventory().cursor.is_some(), "taken");
    assert_eq!(
        w.game.experience().level(&rules),
        level - 2,
        "two levels paid"
    );
}

#[test]
fn creative_pays_nothing() {
    let mut w = world();
    assert!(w.game.can_pay_xp(XpCost::Levels(1000)));
    assert!(w.game.pay_xp(XpCost::Levels(1000)));
    assert_eq!(w.game.experience().points, 0);
    w.game.set_mode(GameMode::Survival);
    assert!(!w.game.can_pay_xp(XpCost::Levels(1)));
    assert!(!w.game.pay_xp(XpCost::Points(1)));
}
