#![allow(clippy::unwrap_used)]

use super::tests::{content, new_world, settings};
use super::*;
use crate::loader::tests::loader;
use crate::rules::BlockRules;
use crate::save::SavedBlockEntity;
use strata_core::inventory::Container;
use strata_core::storage::{filter_of, set_filter_cell};
use strata_protocol::GameMode;

#[test]
fn furnace_modules_saved_after_the_fuel_move_to_the_upgrade_slots() {
    let (saves, folder, meta) = new_world("old-modules");
    let content = content();
    let dimension = DimensionId("strata:terra".parse().unwrap());
    let id = |name: &str| -> Identifier { name.parse().unwrap() };
    let stack = |name: &str, count| {
        Some(crate::save::SavedStack {
            item: id(name),
            count,
            durability: None,
            data: Default::default(),
        })
    };
    let old = SavedBlockEntity {
        pos: [1, 64, 1],
        slots: vec![
            stack("strata:iron_ore", 4),
            stack("strata:coal", 2),
            None,
            stack("strata:speed_module", 1),
        ],
        upgrades: Vec::new(),
        data: Default::default(),
        furnace: Some(Default::default()),
    };
    let data = crate::save::BlockEntitiesData {
        entities: vec![old],
    };
    folder.write_block_entities(&dimension, &data).unwrap();
    let persistence = Persistence::new(settings(&folder, meta), Arc::clone(&content));
    let entities = persistence.block_entities(&dimension);
    let entity = &entities[&BlockPos::new(1, 64, 1)];
    let speed = content.items.key(&id("strata:speed_module")).unwrap();
    assert_eq!(entity.container.len(), 3, "input, fuel, output");
    assert_eq!(
        entity.upgrades.get(0).map(|s| s.item),
        Some(speed),
        "module kept"
    );

    let rules = BlockRules::new(&content);
    let body = Body::at(DVec3::new(0.5, 70.0, 0.5));
    let mut game = Game::new(rules.clone(), 5_000, body, GameMode::Survival);
    let furnace = content.blocks.key(&id("strata:iron_furnace")).unwrap();
    let layout = rules.layout(furnace).unwrap();
    assert_eq!((layout.storage, layout.upgrades), (3, 1));
    game.set_block_entities(entities);
    assert!(game.furnace_is_active(BlockPos::new(1, 64, 1)));
    std::fs::remove_dir_all(saves).unwrap();
}

#[test]
fn an_upgraded_chest_comes_back_with_its_upgrades_and_filter() {
    let (saves, folder, meta) = new_world("upgraded-chest");
    let content = content();
    let dimension = DimensionId("strata:terra".parse().unwrap());
    let mut persistence = Persistence::new(settings(&folder, meta), Arc::clone(&content));
    let rules = BlockRules::new(&content);
    let body = Body::at(DVec3::new(0.5, 70.0, 0.5));
    let mut game = Game::new(rules.clone(), 5_000, body, GameMode::Survival);
    let item = |name: &str| content.items.key(&name.parse().unwrap()).unwrap();
    let mut chest = BlockEntity {
        container: Container::new(81),
        upgrades: Container::new(3),
        ..BlockEntity::default()
    };
    chest.container.slots[80] = Some(ItemStack::new(item("strata:diamond"), 12, &content.items));
    let mut filter = ItemStack::new(item("strata:filter_upgrade"), 1, &content.items);
    set_filter_cell(&mut filter, 2, Some(item("strata:diamond")), &content.items);
    chest.upgrades.slots[1] = Some(filter);
    chest.upgrades.slots[2] = Some(ItemStack::new(
        item("strata:magnet_upgrade"),
        1,
        &content.items,
    ));
    let pos = BlockPos::new(3, 64, 3);
    game.block_entities.insert(pos, chest.clone());
    persistence.save(&game, &mut loader(), &dimension, None);

    let reopened = Persistence::new(
        settings(&folder, folder.read_meta().unwrap()),
        content.clone(),
    );
    let mut back = Game::new(rules, 5_000, body, GameMode::Survival);
    back.set_block_entities(reopened.block_entities(&dimension));
    assert_eq!(
        back.block_entities[&pos], chest,
        "contents, upgrades and filter kept"
    );
    let filter = back.block_entities[&pos].upgrades.get(1).unwrap();
    let cells = filter_of(filter, &content.items).cells;
    assert_eq!(cells[2], Some(item("strata:diamond")));
    assert!(back.has_magnet(pos), "its magnet works again");
    std::fs::remove_dir_all(saves).unwrap();
}

#[test]
fn a_furnace_file_written_before_upgrade_slots_loads_with_its_module() {
    let (saves, folder, meta) = new_world("old-text");
    let content = content();
    let dimension = DimensionId("strata:terra".parse().unwrap());
    let text = r#"BlockEntities(
    entities: [
        BlockEntity(
            pos: (2, 64, 2),
            slots: [
                Some(Stack(item: "strata:iron_ore", count: 3)),
                None,
                Some(Stack(item: "strata:iron_ingot", count: 1)),
                Some(Stack(item: "strata:output_module", count: 1)),
            ],
            data: {},
            furnace: Some(Furnace(burn_left: 0, burn_total: 0, progress: 0)),
        ),
    ],
)"#;
    let path = folder.dir.join("block_entities/strata/terra.ron");
    std::fs::create_dir_all(path.parent().unwrap()).unwrap();
    std::fs::write(&path, text).unwrap();
    let persistence = Persistence::new(settings(&folder, meta), Arc::clone(&content));
    let entities = persistence.block_entities(&dimension);
    let entity = &entities[&BlockPos::new(2, 64, 2)];
    let output = content
        .items
        .key(&"strata:output_module".parse().unwrap())
        .unwrap();
    assert_eq!(entity.container.len(), 3);
    assert_eq!(entity.upgrades.get(0).map(|s| s.item), Some(output));
    std::fs::remove_dir_all(saves).unwrap();
}

#[test]
fn chests_and_items_on_the_ground_are_saved() {
    let (saves, folder, meta) = new_world("chests");
    let content = content();
    let dimension = DimensionId("strata:terra".parse().unwrap());
    let mut persistence = Persistence::new(settings(&folder, meta), Arc::clone(&content));
    let mut game = Game::new(
        BlockRules::new(&content),
        5_000,
        Body::at(DVec3::new(0.5, 70.0, 0.5)),
        GameMode::Survival,
    );
    let stone = content.items.key(&"strata:stone".parse().unwrap()).unwrap();
    let mut chest = BlockEntity {
        container: strata_core::inventory::Container::new(27),
        ..BlockEntity::default()
    };
    chest.container.slots[26] = Some(ItemStack::new(stone, 12, &content.items));
    let pos = BlockPos::new(3, 64, -9);
    game.block_entities.insert(pos, chest.clone());
    game.block_entities
        .insert(BlockPos::new(0, 1, 0), BlockEntity::default());
    game.spawn_drop(
        ItemStack::new(stone, 5, &content.items),
        DVec3::new(9.5, 70.0, 2.5),
        DVec3::ZERO,
    );
    persistence.save(&game, &mut loader(), &dimension, None);

    let reopened = Persistence::new(settings(&folder, folder.read_meta().unwrap()), content);
    let entities = reopened.block_entities(&dimension);
    assert_eq!(entities.len(), 1, "empty containers are not written");
    assert_eq!(entities.get(&pos), Some(&chest));
    let drops = reopened.drops(&dimension);
    assert_eq!(drops.len(), 1);
    assert_eq!((drops[0].0.item, drops[0].0.count), (stone, 5));
    assert_eq!(drops[0].1.position, DVec3::new(9.5, 70.0, 2.5));
    std::fs::remove_dir_all(saves).unwrap();
}

#[test]
fn a_double_chest_comes_back_whole() {
    let (saves, folder, meta) = new_world("double");
    let content = content();
    let dimension = DimensionId("strata:terra".parse().unwrap());
    let mut persistence = Persistence::new(settings(&folder, meta), Arc::clone(&content));
    let rules = BlockRules::new(&content);
    let body = Body::at(DVec3::new(0.5, 70.0, 0.5));
    let mut game = Game::new(rules.clone(), 5_000, body, GameMode::Survival);
    let dirt = content.items.key(&"strata:dirt".parse().unwrap()).unwrap();
    let halves = [BlockPos::new(4, 64, 4), BlockPos::new(5, 64, 4)];
    for (pos, count) in halves.into_iter().zip([3, 60]) {
        let mut entity = BlockEntity {
            container: strata_core::inventory::Container::new(27),
            ..BlockEntity::default()
        };
        entity.container.slots[26] = Some(ItemStack::new(dirt, count, &content.items));
        game.block_entities.insert(pos, entity);
    }
    let saved = game.block_entities.clone();
    persistence.save(&game, &mut loader(), &dimension, None);

    let reopened = Persistence::new(settings(&folder, folder.read_meta().unwrap()), content);
    let mut back = Game::new(rules, 5_000, body, GameMode::Survival);
    back.set_block_entities(reopened.block_entities(&dimension));
    assert_eq!(back.block_entities, saved);
    assert_eq!(back.ecs.drops.len(), 0, "nothing over-full to throw");
    std::fs::remove_dir_all(saves).unwrap();
}
