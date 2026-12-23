#![allow(clippy::unwrap_used)]

use super::bag_tests::{contents, slot};
use super::death_tests::{died, kill, loaded, totals};
use super::storage_tests::{item, put};
use super::tests::World;
use super::vitals_tests::{place_body, put_block};
use super::*;
use strata_core::inventory::{ACCESSORIES, ARMOR, BACK, DataValue};
use strata_core::survival::{DeathItems, engine};
use strata_protocol::ServerMessage;

const GRAVE: BlockPos = BlockPos::new(8, 64, 8);

fn buried() -> World {
    let mut w = loaded();
    w.game.set_death_items(DeathItems::Tomb);
    w
}

fn gravestone(w: &World) -> BlockId {
    w.game.rules.gravestone().unwrap()
}

fn open(w: &mut World, pos: BlockPos) {
    w.game.respawn(&w.loader);
    w.game.use_block(&mut w.loader, pos, [8; 3]);
}

#[test]
fn a_gravestone_keeps_everything_where_the_player_died() {
    let mut w = buried();
    let before = totals(&w);
    kill(&mut w);
    let view = died(&mut w).unwrap();
    assert_eq!(view.tomb, Some(GRAVE));
    assert_eq!(view.items, DeathItems::Tomb);
    assert_eq!(w.loader.block(GRAVE), Some(gravestone(&w)));
    assert_eq!(w.game.ecs.drops.len(), 0);
    assert_eq!(w.game.ecs.orbs.len(), 0);
    assert_eq!(totals(&w), before);
    assert_eq!(w.game.experience(w.game.player).points, 0);
}

#[test]
fn its_owner_gets_everything_back_in_the_same_slots() {
    let mut w = buried();
    let before = totals(&w);
    kill(&mut w);
    open(&mut w, GRAVE);
    assert_eq!(w.loader.block(GRAVE), Some(BlockId::AIR));
    assert_eq!(totals(&w), before);
    assert_eq!(w.game.ecs.drops.len(), 0);
    assert_eq!(slot(&w, 0).unwrap().item, item(&w, "strata:dirt"));
    assert_eq!(slot(&w, 20).unwrap().item, item(&w, "strata:gravel"));
    let helmet = item(&w, "strata:diamond_plate_helmet");
    assert_eq!(slot(&w, ARMOR.start).unwrap().item, helmet);
    let ring = item(&w, "strata:ring_of_vitality");
    assert_eq!(slot(&w, ACCESSORIES.start).unwrap().item, ring);
    let bag = slot(&w, BACK).unwrap();
    assert_eq!(
        contents(&w, &bag)
            .stacks()
            .map(|s| u32::from(s.count))
            .sum::<u32>(),
        40
    );
    assert!(w.game.experience(w.game.player).points > 0);
    assert!(w.game.take_messages().iter().any(|m| matches!(
        m,
        ServerMessage::Notice(notice) if notice.key == "tomb-recovered"
    )));
}

#[test]
fn a_taken_slot_sends_its_stack_elsewhere_in_the_inventory() {
    let mut w = buried();
    kill(&mut w);
    w.game.respawn(&w.loader);
    put(&mut w, 0, "strata:cobblestone", 5);
    w.game.use_block(&mut w.loader, GRAVE, [8; 3]);
    assert_eq!(slot(&w, 0).unwrap().item, item(&w, "strata:cobblestone"));
    let dirt = item(&w, "strata:dirt");
    assert_eq!(w.game.inventory().slots.count(dirt), 12);
}

#[test]
fn only_its_owner_opens_it_and_nothing_breaks_it() {
    let mut w = buried();
    kill(&mut w);
    let entity = w.game.block_entities.get_mut(&GRAVE).unwrap();
    entity
        .data
        .0
        .insert(engine("owner"), DataValue::Text("someone else".into()));
    open(&mut w, GRAVE);
    assert_eq!(w.loader.block(GRAVE), Some(gravestone(&w)));
    assert!(w.game.break_block(&mut w.loader, GRAVE).is_empty());
    let stone = gravestone(&w);
    assert!(!w.game.rules.is_breakable(stone));
    assert!(!w.game.rules.is_replaceable(stone));
    assert!(w.content.blocks.get(stone).unwrap().flammability.is_none());
}

#[test]
fn a_gravestone_goes_beside_lava_or_rises_out_of_a_lava_lake_and_the_void() {
    let mut w = buried();
    put_block(&mut w, GRAVE, "strata:lava");
    kill(&mut w);
    let tomb = died(&mut w).unwrap().tomb.unwrap();
    assert_eq!(tomb.y, 64);
    assert!((tomb.x - 8).abs() <= 1 && (tomb.z - 8).abs() <= 1 && tomb != GRAVE);
    let mut w = buried();
    for (x, y, z) in
        (6..=10).flat_map(|x| (63..=65).flat_map(move |y| (6..=10).map(move |z| (x, y, z))))
    {
        put_block(&mut w, BlockPos::new(x, y, z), "strata:lava");
    }
    kill(&mut w);
    assert_eq!(died(&mut w).unwrap().tomb, Some(BlockPos::new(8, 66, 8)));
    let mut w = buried();
    place_body(&mut w, DVec3::new(8.5, -40.0, 8.5));
    kill(&mut w);
    assert_eq!(died(&mut w).unwrap().tomb, Some(GRAVE));
}

#[test]
fn nothing_to_keep_means_no_gravestone() {
    let mut w = super::storage_tests::survival();
    w.game.set_death_items(DeathItems::Tomb);
    kill(&mut w);
    let view = died(&mut w).unwrap();
    assert_eq!((view.items, view.tomb), (DeathItems::Tomb, None));
    assert_eq!(w.loader.block(GRAVE), Some(BlockId::AIR));
}

#[test]
fn a_gravestone_broken_in_creative_leaves_its_experience() {
    let mut w = buried();
    kill(&mut w);
    w.game.respawn(&w.loader);
    w.game.set_mode(strata_protocol::GameMode::Creative);
    super::tests::wait(&mut w, 2);
    assert!(!w.game.break_block(&mut w.loader, GRAVE).is_empty());
    assert!(w.game.ecs.orbs.iter().map(|(_, o)| o.points).sum::<u32>() > 0);
    assert!(w.game.ecs.drops.len() > 0);
}

#[test]
fn sneaking_places_against_a_gravestone_instead_of_opening_it() {
    let mut w = buried();
    kill(&mut w);
    w.game.respawn(&w.loader);
    w.game.ecs.controls.get_mut(w.game.player).unwrap().sneaking = true;
    w.game.use_block(&mut w.loader, GRAVE, [8; 3]);
    assert_eq!(w.loader.block(GRAVE), Some(gravestone(&w)));
}
