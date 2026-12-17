#![allow(clippy::unwrap_used)]

use super::tests::{content, new_world, settings};
use super::*;
use crate::loader::tests::loader;
use crate::rules::BlockRules;
use strata_core::advancement::SavedProgress;
use strata_protocol::GameMode;

#[test]
fn progress_is_saved_with_the_player_and_older_players_have_none() {
    let (saves, folder, meta) = new_world("progress");
    let content = content();
    let dimension = DimensionId("strata:terra".parse().unwrap());
    let mut persistence = Persistence::new(settings(&folder, meta), Arc::clone(&content));
    let body = Body::at(DVec3::new(0.5, 70.0, 0.5));
    let mut game = Game::new(BlockRules::new(&content), 5_000, body, GameMode::Survival);
    let log = content
        .items
        .key(&"strata:oak_log".parse().unwrap())
        .unwrap();
    assert!(game.give(ItemStack::new(log, 1, &content.items)).is_none());
    game.take_messages();
    let saved = game.saved_progress();
    assert_eq!(saved.done, ["strata:first_log".parse().unwrap()]);
    persistence.save(&game, &mut loader(), &dimension, None);
    let reopened = Persistence::new(
        settings(&folder, folder.read_meta().unwrap()),
        content.clone(),
    );
    assert_eq!(
        reopened.player_start(&dimension, || DVec3::ZERO).progress,
        saved
    );

    let player = folder.read_player().unwrap().unwrap();
    let text = ron::to_string(&player).unwrap();
    let cut = text.rfind(",progress:").unwrap();
    let older: PlayerData = ron::from_str(&format!("{})", &text[..cut])).unwrap();
    assert_eq!(older.progress, SavedProgress::default());
    std::fs::remove_dir_all(saves).unwrap();
}
