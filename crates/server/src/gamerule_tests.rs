#![allow(clippy::unwrap_used)]

use super::tests::setup;
use super::*;
use strata_core::survival::DeathItems;

fn open<'a>(game: &'a mut Game, meta: &'a mut WorldMeta, content: &'a Content) -> Console<'a> {
    Console {
        game,
        meta,
        content,
        cycle: DayCycle::default(),
    }
}

#[test]
fn gamerule_lists_reads_and_writes_the_world_options() {
    let (mut game, mut meta, content) = setup();
    let mut console = open(&mut game, &mut meta, &content);
    let list = console.run("/gamerule").feedback;
    assert_eq!(list.key, "command-gamerule-list");
    assert!(list.args[0].1.contains("hunger = true"));
    let read = console.run("gamerule on_death").feedback;
    assert_eq!(
        (read.key.as_str(), read.args[1].1.as_str()),
        ("command-gamerule-is", "drop")
    );
    let set = console.run("gamerule on_death keep").feedback;
    assert_eq!(set.key, "command-gamerule-set");
    assert_eq!(
        console.run("gamerule hunger off").feedback.args[1].1,
        "false"
    );
    console.run("gamerule storage_magnets false");
    console.run("gamerule item_lifetime 30");
    console.run("gamerule discover_stats false");
    console.run("gamerule structural_integrity false");
    console.run("gamerule structural_radius 24");
    assert!(console.run("gamerule structural_radius 2").feedback.error);
    assert!(
        console.run("gamerule needs_rate 5").feedback.error,
        "under 10"
    );
    assert!(console.run("gamerule on_death maybe").feedback.error);
    assert_eq!(
        console.run("gamerule flying").feedback.key,
        "command-gamerule-unknown"
    );
    assert_eq!(meta.on_death, DeathItems::Keep);
    assert!(!meta.survival.hunger && !meta.storage_magnets && !meta.discovery.stats);
    assert_eq!(meta.item_lifetime, Some(30));
    assert!(!meta.structure.enabled);
    assert_eq!(meta.structure.radius, 24);
    let told = game.take_messages();
    assert!(told.contains(&strata_protocol::ServerMessage::StructuralIntegrity(None)));
    assert!(!game.discovery().stats, "creative knows everything anyway");
    console_default_lifetime(&mut game, &mut meta, &content);
}

fn console_default_lifetime(game: &mut Game, meta: &mut WorldMeta, content: &Content) {
    let mut console = open(game, meta, content);
    assert_eq!(
        console.run("gamerule item_lifetime default").feedback.args[1].1,
        "default"
    );
    assert_eq!(meta.item_lifetime, None);
}

#[test]
fn gamemode_changes_the_player_only_and_marks_the_world() {
    let (mut game, mut meta, content) = setup();
    meta.mode = GameMode::Survival;
    meta.commands = Some(true);
    let mut console = open(&mut game, &mut meta, &content);
    assert!(!console.meta.commands_used);
    assert_eq!(console.run("gamemode flying").feedback.key, "command-usage");
    let reading = console.run("seed");
    assert!(!reading.feedback.error);
    assert!(!console.meta.commands_used, "reading the seed is no cheat");
    let done = console.run("gamemode adventure").feedback;
    assert_eq!(done.key, "command-gamemode-now");
    assert_eq!(done.args[0].1, "ui-mode-adventure");
    assert!(meta.commands_used);
    assert_eq!(meta.mode, GameMode::Survival, "the world's default stays");
    assert_eq!(game.mode(), GameMode::Adventure);
}

#[test]
fn commands_stay_off_where_not_allowed_and_locked_worlds_keep_watching() {
    let (mut game, mut meta, content) = setup();
    meta.commands = Some(false);
    let mut console = open(&mut game, &mut meta, &content);
    assert_eq!(
        console.run("gamemode survival").feedback.key,
        "command-not-allowed"
    );
    assert_eq!(
        console.run("gamerule hunger").feedback.key,
        "command-not-allowed"
    );
    assert!(!meta.commands_used);
    meta.commands = Some(true);
    game.lock();
    let mut console = open(&mut game, &mut meta, &content);
    assert_eq!(
        console.run("gamemode creative").feedback.key,
        "command-world-locked"
    );
    assert_eq!(game.mode(), GameMode::Spectator);
}

#[test]
fn reading_does_not_mark_the_world_and_hardcore_cannot_be_undone() {
    let (mut game, mut meta, content) = setup();
    meta.hardcore = true;
    let mut console = open(&mut game, &mut meta, &content);
    for read in [
        "gamerule",
        "gamerule hunger",
        "time query",
        "xp",
        "fluids query",
    ] {
        assert!(!console.run(read).feedback.error, "{read}");
    }
    assert!(!console.meta.commands_used, "reading is no cheat");
    let refused = console.run("gamerule hardcore false").feedback;
    assert_eq!(refused.key, "command-gamerule-read-only");
    assert!(console.meta.hardcore && !console.meta.commands_used);
    console.run("gamerule hunger false");
    assert!(meta.commands_used, "a change marks");
}
