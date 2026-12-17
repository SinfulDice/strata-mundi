#![allow(clippy::unwrap_used)]

use super::tests::{content, new_world, settings};
use super::*;
use crate::game::CampSite;
use crate::loader::tests::loader;
use crate::rules::BlockRules;
use strata_core::inventory::Container;
use strata_protocol::GameMode;

#[test]
fn the_camp_the_journal_marks_and_food_on_the_fire_are_saved() {
    let (saves, folder, meta) = new_world("camp");
    let content = content();
    let terra: Identifier = "strata:terra".parse().unwrap();
    let dimension = DimensionId(terra.clone());
    let mut persistence = Persistence::new(settings(&folder, meta), Arc::clone(&content));
    let rules = BlockRules::new(&content);
    let body = Body::at(DVec3::new(0.5, 70.0, 0.5));
    let mut game = Game::new(rules.clone(), 5_000, body, GameMode::Survival);
    game.set_world_seed(1, &dimension);
    let site = CampSite {
        dimension: terra.clone(),
        tent: Some(BlockPos::new(3, 64, 1)),
        wake: BlockPos::new(4, 64, 4),
    };
    game.set_camp(Some(site.clone()));
    let lines = vec!["strata:camp_arrival".parse().unwrap()];
    let marks = vec![crate::save::SavedPlace {
        dimension: terra.clone(),
        pos: [100, 70, -50],
    }];
    game.restore_journal(lines.clone(), marks.clone());
    let apple = content.items.key(&"strata:apple".parse().unwrap()).unwrap();
    let mut fire = BlockEntity {
        container: Container::new(4),
        ..BlockEntity::default()
    };
    fire.container.slots[1] = Some(ItemStack::new(apple, 1, &content.items));
    let key = "strata:grill_progress".parse().unwrap();
    let progress = (0..4)
        .map(|t| strata_core::inventory::DataValue::Int(t * 10))
        .collect();
    fire.data
        .set(key, strata_core::inventory::DataValue::List(progress));
    let at = BlockPos::new(5, 64, 5);
    game.block_entities.insert(at, fire.clone());
    persistence.save(&game, &mut loader(), &dimension, None);

    let meta = folder.read_meta().unwrap();
    let saved_camp = meta.camp.clone().unwrap();
    assert_eq!(crate::start_camp::site(&saved_camp), site);
    let reopened = Persistence::new(settings(&folder, meta), content.clone());
    let start = reopened.player_start(&dimension, || DVec3::ZERO);
    assert_eq!((start.journal, start.marks), (lines, marks));
    let mut back = Game::new(rules, 5_000, body, GameMode::Survival);
    back.set_block_entities(reopened.block_entities(&dimension));
    assert_eq!(back.block_entities[&at], fire);
    std::fs::remove_dir_all(saves).unwrap();
}
