#![allow(clippy::unwrap_used)]

use super::tests::{content, new_world, settings};
use super::*;
use crate::loader::tests::loader;
use crate::rules::BlockRules;
use crate::save::{BlockNames, RegionStore};
use strata_core::book::{Book, set_compass_target};
use strata_core::chunk::Column;
use strata_core::coords::ColumnPos;
use strata_core::inventory::{Container, OFFHAND, PlayerInventory};
use strata_protocol::GameMode;

#[test]
fn written_books_and_turned_compasses_come_back_as_left() {
    let (saves, folder, meta) = new_world("books");
    let content = content();
    let dimension = DimensionId("strata:terra".parse().unwrap());
    let mut persistence = Persistence::new(settings(&folder, meta), Arc::clone(&content));
    let rules = BlockRules::new(&content);
    let body = Body::at(DVec3::new(0.5, 70.0, 0.5));
    let mut game = Game::new(rules.clone(), 5_000, body, GameMode::Survival);
    let item = |name: &str| content.items.key(&name.parse().unwrap()).unwrap();
    let stack = |name: &str| ItemStack::new(item(name), 1, &content.items);

    let mut written = stack("strata:written_book");
    Book {
        pages: vec!["Première page".into(), "Fin.".into()],
        title: Some("Carnet".into()),
        author: Some("Moi".into()),
        generation: 1,
    }
    .write(&mut written.data);
    let mut draft = stack("strata:writable_book");
    Book {
        pages: vec!["Brouillon".into()],
        ..Book::default()
    }
    .write(&mut draft.data);
    let mut compass = stack("strata:compass");
    set_compass_target(&mut compass.data, "strata:bed".parse().unwrap());
    let mut inventory = PlayerInventory::default();
    inventory.slots.slots[0] = Some(draft);
    inventory.slots.slots[OFFHAND] = Some(compass);
    game.set_inventory(inventory.clone());
    let mut shelf = BlockEntity {
        container: Container::new(27),
        ..BlockEntity::default()
    };
    shelf.container.slots[4] = Some(written);
    let at = BlockPos::new(3, 64, 3);
    game.block_entities.insert(at, shelf.clone());
    persistence.save(&game, &mut loader(), &dimension, None);

    let reopened = Persistence::new(
        settings(&folder, folder.read_meta().unwrap()),
        content.clone(),
    );
    let start = reopened.player_start(&dimension, || DVec3::ZERO);
    assert_eq!(start.inventory, inventory);
    let mut back = Game::new(rules, 5_000, body, GameMode::Survival);
    back.set_block_entities(reopened.block_entities(&dimension));
    assert_eq!(back.block_entities[&at], shelf);
    std::fs::remove_dir_all(saves).unwrap();
}

#[test]
fn ropes_and_folding_ladders_are_saved_with_the_world() {
    let content = content();
    let dir = std::env::temp_dir().join(format!("strata-ropes-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    let names = Arc::new(BlockNames::new(&content.blocks));
    let block = |name: &str| content.blocks.key(&name.parse().unwrap()).unwrap();
    let pos = ColumnPos { x: 2, z: -3 };
    let mut column = Column::empty(pos);
    for y in 40..60 {
        column.set(4, y, 4, block("strata:rope"));
    }
    for y in 40..44 {
        column.set(6, y, 6, block("strata:folding_ladder"));
    }
    let mut store = RegionStore::on_disk(dir.clone(), Arc::clone(&names));
    store.store(&column);
    store.flush().unwrap();
    let mut reopened = RegionStore::on_disk(dir.clone(), names);
    assert_eq!(reopened.load(pos), Some(column));
    std::fs::remove_dir_all(dir).unwrap();
}
