//! What an explosion breaks, spares and hurts, whoever sets it off.

#![allow(clippy::unwrap_used)]

use super::companions::species_tests::tamed;
use super::mob_tests::{body, field, fill, spawn, state};
use super::tests::{World, block, wait};
use super::vitals_tests::{health, place_body, put_block, set_health};
use super::*;
use std::collections::BTreeMap;
use strata_core::blast::Blast;
use strata_core::inventory::ItemStack;

const BLAST: Blast = Blast {
    power: 5.0,
    reach: 6.0,
    damage: 12.0,
    push: 1.0,
};
const AT: DVec3 = DVec3::new(8.5, 64.5, 8.5);

fn blow_up(w: &mut World) -> Vec<BlockChange> {
    let mut changes = Vec::new();
    w.game
        .explode(&mut w.loader, (&BLAST, AT, None), &mut changes);
    changes
}

fn far(w: &mut World) {
    w.game.set_mode(GameMode::Survival);
    place_body(w, DVec3::new(-14.5, 64.0, -14.5));
}

/// How many of each item lie around.
fn lying(w: &World) -> BTreeMap<String, u32> {
    let mut found = BTreeMap::new();
    for (_, drop) in w.game.ecs.drops.iter() {
        let name = w.content.items.identifier(drop.stack.item).unwrap();
        *found.entry(name.to_string()).or_default() += u32::from(drop.stack.count);
    }
    found
}

fn count(w: &World, name: &str) -> u32 {
    let wanted = block(&w.content, name);
    let cells =
        (0..=16).flat_map(|x| (56..=70).flat_map(move |y| (0..=16).map(move |z| (x, y, z))));
    cells
        .filter(|&(x, y, z)| w.loader.block(BlockPos::new(x, y, z)) == Some(wanted))
        .count() as u32
}

#[test]
fn every_block_broken_leaves_its_item_in_few_heaps() {
    let mut w = field();
    far(&mut w);
    fill(&mut w, [6, 64, 10], [10, 66, 10], "strata:oak_planks");
    fill(&mut w, [6, 64, 11], [6, 64, 11], "strata:oak_planks");
    fill(&mut w, [7, 66, 9], [9, 66, 9], "strata:torch");
    fill(&mut w, [9, 64, 8], [9, 64, 8], "strata:oak_door__west");
    fill(
        &mut w,
        [9, 65, 8],
        [9, 65, 8],
        "strata:oak_door__west_upper",
    );
    let planks = count(&w, "strata:oak_planks");
    let stone = count(&w, "strata:stone");
    let changes = blow_up(&mut w);
    let gone = planks - count(&w, "strata:oak_planks");
    let dug = stone - count(&w, "strata:stone");
    assert!(gone > 0 && dug > 0 && !changes.is_empty(), "{gone} {dug}");
    let items = lying(&w);
    assert_eq!(items.get("strata:oak_planks"), Some(&gone), "{items:?}");
    assert_eq!(items.get("strata:cobblestone"), Some(&dug), "{items:?}");
    assert_eq!(
        items.get("strata:oak_door"),
        Some(&1),
        "one door: {items:?}"
    );
    let torches = 3 - count(&w, "strata:torch");
    assert_eq!(items.get("strata:torch").copied().unwrap_or(0), torches);
    assert!(w.game.ecs.drops.len() < 10, "{}", w.game.ecs.drops.len());
}

#[test]
fn what_holds_things_and_what_lies_on_the_ground_are_spared() {
    let mut w = field();
    far(&mut w);
    for (x, name) in [
        (7, "strata:chest"),
        (9, "strata:crafting_table"),
        (10, "strata:furnace"),
    ] {
        put_block(&mut w, BlockPos::new(x, 64, 8), name);
    }
    let coal = w
        .content
        .items
        .key(&"strata:coal".parse().unwrap())
        .unwrap();
    let stack = ItemStack::new(coal, 5, &w.game.rules);
    w.game.spawn_drop(stack, AT, DVec3::ZERO);
    blow_up(&mut w);
    for name in ["strata:chest", "strata:crafting_table", "strata:furnace"] {
        assert_eq!(count(&w, name), 1, "{name}");
    }
    assert_eq!(lying(&w).get("strata:coal"), Some(&5));
}

#[test]
fn the_option_and_water_save_the_blocks_not_the_bodies() {
    let hurt = |edit: fn(&mut World)| {
        let mut w = field();
        w.game.set_mode(GameMode::Survival);
        place_body(&mut w, DVec3::new(10.5, 64.0, 8.5));
        edit(&mut w);
        let stone = count(&w, "strata:stone");
        let changes = blow_up(&mut w);
        assert!(changes.is_empty() && count(&w, "strata:stone") == stone);
        20.0 - health(&w)
    };
    assert!(hurt(|w| w.game.set_explosions_break_blocks(false)) > 3.0);
    assert!(hurt(|w| fill(w, [8, 64, 8], [8, 64, 8], "strata:water")) > 3.0);
}

#[test]
fn a_wall_shelters_and_the_harm_fades() {
    let mut w = field();
    w.game.set_mode(GameMode::Survival);
    let mut taken = |x: f64, wall: bool| {
        set_health(&mut w, 20.0);
        place_body(&mut w, DVec3::new(x, 64.0, 8.5));
        w.game
            .ecs
            .healths
            .get_mut(w.game.player)
            .unwrap()
            .invulnerable = 0;
        let name = if wall {
            "strata:obsidian"
        } else {
            "strata:air"
        };
        fill(&mut w, [10, 64, 5], [10, 67, 12], name);
        blow_up(&mut w);
        20.0 - health(&w)
    };
    let (near, far, behind) = (taken(9.5, false), taken(12.5, false), taken(12.5, true));
    assert!(near > far && far > 0.0, "{near} {far}");
    assert_eq!(behind, 0.0);
}

#[test]
fn a_companion_caught_in_it_faints_and_is_not_lost() {
    let mut w = field();
    far(&mut w);
    let dog = tamed(&mut w, "strata:dog", [9.5, 64.0, 8.5]);
    w.game.ecs.healths.get_mut(dog).unwrap().current = 1.0;
    let cow = spawn(&mut w, "strata:cow", [7.0, 64.0, 8.5]);
    blow_up(&mut w);
    assert!(w.game.ecs.mobs.get(dog).is_none());
    let beaten = |message: &ServerMessage| matches!(message, ServerMessage::Notice(notice) if notice.key == "companion-beaten");
    assert!(w.game.take_messages().iter().any(beaten), "resting");
    assert!(body(&w, cow).velocity.x < 0.0, "pushed away");
    assert_eq!(state(&w, cow).struck, None, "nobody's kill");
}

/// A long hall of stone on two walls: the blast takes one wall down.
#[test]
fn a_hole_does_not_bring_the_whole_building_down() {
    let mut w = field();
    far(&mut w);
    fill(&mut w, [6, 64, -14], [6, 67, 30], "strata:oak_planks");
    fill(&mut w, [10, 64, -14], [10, 67, 30], "strata:oak_planks");
    fill(&mut w, [6, 68, -14], [10, 68, 30], "strata:oak_planks");
    let whole = count(&w, "strata:oak_planks");
    let far_roof =
        |w: &World| (-14..0).all(|z| w.loader.block(BlockPos::new(8, 68, z)) != Some(BlockId::AIR));
    let mut changed = blow_up(&mut w).len();
    for _ in 0..100 {
        changed += w.game.tick(&mut w.loader).len();
        wait(&mut w, 1);
    }
    assert!(far_roof(&w));
    assert!(
        changed < 200 && count(&w, "strata:oak_planks") > whole / 2,
        "{changed}"
    );
}
