#![allow(clippy::unwrap_used)]
//! The text of signs and the things on shelves come back as they were saved.

use super::tests::{content, new_world, settings};
use super::*;
use crate::loader::tests::loader;
use crate::rules::BlockRules;
use strata_core::inventory::Container;
use strata_core::sign_text::SignText;
use strata_protocol::GameMode;

const SIGN: BlockPos = BlockPos::new(3, 64, 3);
const SHELF: BlockPos = BlockPos::new(4, 64, 3);

fn game(content: &Content) -> Game {
    let body = Body::at(DVec3::new(0.5, 70.0, 0.5));
    Game::new(BlockRules::new(content), 5_000, body, GameMode::Survival)
}

#[test]
fn signs_and_shelves_come_back_as_they_were() {
    let (saves, folder, meta) = new_world("furniture");
    let content = content();
    let dimension = DimensionId("strata:terra".parse().unwrap());
    let mut persistence = Persistence::new(settings(&folder, meta), Arc::clone(&content));
    let mut before = game(&content);
    let text = SignText(["<c:red>", "{ $x }", "", "l'été"].map(String::from));
    let mut sign = BlockEntity::default();
    text.write_to(&mut sign.data);
    let mut shelf = BlockEntity {
        container: Container::new(3),
        ..BlockEntity::default()
    };
    let item = |name: &str| content.items.key(&name.parse().unwrap()).unwrap();
    let mut worn = ItemStack::new(item("strata:iron_sword"), 1, &content.items);
    worn.durability = Some(7);
    shelf.container.slots[2] = Some(worn);
    before.block_entities.insert(SIGN, sign);
    before.block_entities.insert(SHELF, shelf.clone());
    persistence.save(&before, &mut loader(), &dimension, None);

    let meta = folder.read_meta().unwrap();
    let reopened = Persistence::new(settings(&folder, meta), Arc::clone(&content));
    let mut after = game(&content);
    after.set_block_entities(reopened.block_entities(&dimension));
    let read = SignText::read_from(&after.block_entities[&SIGN].data);
    assert_eq!(read, Some(text), "word for word, markup included");
    assert_eq!(after.block_entities[&SHELF], shelf, "same place, same wear");
    std::fs::remove_dir_all(saves).unwrap();
}

#[test]
fn a_world_from_before_furniture_shows_nothing() {
    let (saves, folder, meta) = new_world("before-furniture");
    let content = content();
    let dimension = DimensionId("strata:terra".parse().unwrap());
    let persistence = Persistence::new(settings(&folder, meta), Arc::clone(&content));
    let mut after = game(&content);
    after.set_block_entities(persistence.block_entities(&dimension));
    let shown = after.column_displays(&loader(), SIGN.column());
    assert!(shown.is_empty());
    std::fs::remove_dir_all(saves).unwrap();
}
