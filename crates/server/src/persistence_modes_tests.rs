#![allow(clippy::unwrap_used)]

use super::tests::{content, new_world, settings};
use super::*;
use crate::loader::tests::loader;
use crate::rules::BlockRules;
use strata_core::survival::{AwayDeath, DeathItems};
use strata_protocol::GameMode;

#[test]
fn world_options_and_the_players_mode_come_back() {
    let (saves, folder, mut meta) = new_world("modes");
    assert!(meta.structure.enabled, "on in new worlds");
    meta.structure.enabled = false;
    meta.monsters = false;
    meta.away_death = AwayDeath::Tomb;
    meta.item_lifetime = Some(0);
    meta.discovery.bestiary = false;
    meta.survival.fall_damage = false;
    meta.on_death = DeathItems::Tomb;
    meta.commands_used = true;
    folder.write_meta(&meta).unwrap();
    let content = content();
    let dimension = DimensionId("strata:terra".parse().unwrap());
    let meta = folder.read_meta().unwrap();
    let mut persistence = Persistence::new(settings(&folder, meta), Arc::clone(&content));
    let body = Body::at(DVec3::new(0.5, 70.0, 0.5));
    let mut game = Game::new(BlockRules::new(&content), 5_000, body, GameMode::Creative);
    game.set_mode(GameMode::Adventure);
    persistence.save(&game, &mut loader(), &dimension, None);

    let reopened = Persistence::new(settings(&folder, folder.read_meta().unwrap()), content);
    let meta = &reopened.meta;
    assert!(!meta.monsters && !meta.discovery.bestiary && !meta.survival.fall_damage);
    assert!(!meta.structure.enabled);
    assert_eq!(
        (meta.away_death, meta.item_lifetime),
        (AwayDeath::Tomb, Some(0))
    );
    assert_eq!(meta.on_death, DeathItems::Tomb);
    assert!(meta.commands_used && !meta.locked);
    let start = reopened.player_start(&dimension, || DVec3::ZERO);
    assert_eq!(start.mode, Some(GameMode::Adventure));
    let summary = &crate::save::list(&saves)[0];
    assert!(summary.cheated && !summary.hardcore);
    std::fs::remove_dir_all(saves).unwrap();
}

#[test]
fn a_hardcore_world_stays_locked_once_its_player_died() {
    let (saves, folder, mut meta) = new_world("locked");
    meta.hardcore = true;
    folder.write_meta(&meta).unwrap();
    let content = content();
    let dimension = DimensionId("strata:terra".parse().unwrap());
    let meta = folder.read_meta().unwrap();
    let mut persistence = Persistence::new(settings(&folder, meta), Arc::clone(&content));
    let body = Body::at(DVec3::new(0.5, 70.0, 0.5));
    let mut game = Game::new(BlockRules::new(&content), 5_000, body, GameMode::Survival);
    game.lock();
    persistence.save(&game, &mut loader(), &dimension, None);

    let summary = &crate::save::list(&saves)[0];
    assert!(summary.hardcore && summary.locked);
    let reopened = Persistence::new(settings(&folder, folder.read_meta().unwrap()), content);
    assert!(reopened.meta.locked);
    let start = reopened.player_start(&dimension, || DVec3::ZERO);
    assert_eq!(start.mode, Some(GameMode::Spectator));
    std::fs::remove_dir_all(saves).unwrap();
}

#[test]
fn a_hardcore_death_is_on_disk_at_once() {
    let (saves, folder, mut meta) = new_world("hardcore-death");
    meta.hardcore = true;
    folder.write_meta(&meta).unwrap();
    let content = content();
    let dimension = DimensionId("strata:terra".parse().unwrap());
    let meta = folder.read_meta().unwrap();
    let mut persistence = Persistence::new(settings(&folder, meta), Arc::clone(&content));
    let body = Body::at(DVec3::new(0.5, 70.0, 0.5));
    let mut game = Game::new(BlockRules::new(&content), 5_000, body, GameMode::Survival);
    game.set_hardcore(true);
    let mut loader = loader();
    game.hurt(game.player, &strata_core::survival::engine("fall"), 1000.0);
    game.tick(&mut loader);
    assert!(game.is_dead() && game.is_locked());
    assert!(game.take_save_due(), "the server saves right away");
    assert!(
        !game.set_mode(GameMode::Creative),
        "locked even before watching"
    );
    persistence.save(&game, &mut loader, &dimension, None);

    let summary = &crate::save::list(&saves)[0];
    assert!(summary.hardcore && summary.locked, "grey heart");
    let reopened = Persistence::new(settings(&folder, folder.read_meta().unwrap()), content);
    assert!(reopened.meta.locked);
    assert!(
        reopened
            .player_start(&dimension, || DVec3::ZERO)
            .death
            .is_some()
    );
    std::fs::remove_dir_all(saves).unwrap();
}

#[test]
fn older_worlds_open_with_the_default_options() {
    let old: crate::save::WorldMeta = ron::from_str(
        r#"World(format: 1, game_version: "0.2.1", name: "old", seed: 7, seed_text: "",
            mode: Survival, border: 1000, created: 0, last_played: 0, play_ticks: 0)"#,
    )
    .unwrap();
    assert!(old.monsters && !old.locked && !old.commands_used);
    assert_eq!(old.away_death, AwayDeath::Drop);
    assert_eq!(old.item_lifetime, None);
    assert_eq!(old.discovery, strata_core::discovery::Discovery::default());
    assert!(old.survival.fall_damage);
    let player: crate::save::PlayerData = ron::from_str(
        r#"Player(dimension: "strata:terra", body: (position: (0.5, 70.0, 0.5),
            velocity: (0.0, 0.0, 0.0), on_ground: true, flying: false))"#,
    )
    .unwrap();
    assert_eq!(player.mode, None, "the world's mode then");
}

#[test]
fn worlds_older_than_structural_integrity_keep_it_off() {
    let (saves, _, meta) = new_world("older-structure");
    let text = ron::to_string(&meta).unwrap();
    let start = text.find("structure:").unwrap();
    let end = start + text[start..].find(')').unwrap() + 1;
    let older = format!("{}{}", &text[..start], &text[end..]).replace(",,", ",");
    let older: crate::save::WorldMeta = ron::from_str(&older).unwrap();
    assert!(!older.structure.enabled);
    assert_eq!(
        meta.structure,
        strata_core::structure::StructureSettings::default()
    );
    std::fs::remove_dir_all(saves).unwrap();
}

#[test]
fn a_stopped_day_cycle_keeps_the_hour_while_the_world_goes_on() {
    let (saves, folder, mut meta) = new_world("day-cycle");
    meta.day_time = 6_000;
    meta.day_cycle = false;
    let mut persistence = Persistence::new(settings(&folder, meta), content());
    let played = persistence.meta.play_ticks;
    for _ in 0..50 {
        persistence.count_tick();
    }
    assert_eq!(persistence.meta.day_time, 6_000);
    assert_eq!(persistence.meta.play_ticks, played + 50);
    persistence.meta.day_cycle = true;
    persistence.count_tick();
    assert_eq!(persistence.meta.day_time, 6_001);
    std::fs::remove_dir_all(saves).unwrap();
}
