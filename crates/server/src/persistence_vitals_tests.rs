#![allow(clippy::unwrap_used)]

use super::tests::{content, new_world, settings};
use super::*;
use crate::loader::tests::loader;
use crate::rules::BlockRules;
use strata_core::survival::{EffectGrant, SurvivalOptions};
use strata_protocol::GameMode;

#[test]
fn the_gauges_and_the_survival_options_come_back() {
    let (saves, folder, mut meta) = new_world("vitals");
    assert_eq!(meta.survival, SurvivalOptions::default());
    meta.survival = SurvivalOptions {
        hunger: true,
        thirst: false,
        stamina: true,
        temperature: false,
        fall_damage: true,
        rate: 50,
    };
    folder.write_meta(&meta).unwrap();
    let content = content();
    let dimension = DimensionId("strata:terra".parse().unwrap());
    let meta = folder.read_meta().unwrap();
    let mut persistence = Persistence::new(settings(&folder, meta), Arc::clone(&content));
    let body = Body::at(DVec3::new(0.5, 70.0, 0.5));
    let mut game = Game::new(BlockRules::new(&content), 5_000, body, GameMode::Survival);
    let mut saved = game.saved_vitals().unwrap();
    saved.health = 9.0;
    saved.needs.food = 11.0;
    saved.needs.thirst = 3.0;
    saved.temperature.felt = Some(3.5);
    saved.temperature.wetness = 0.5;
    saved.effects.give(&EffectGrant {
        effect: "strata:bleeding".parse().unwrap(),
        seconds: 20.0,
        strength: 1.0,
    });
    game.restore_vitals(saved.clone());
    persistence.save(&game, &mut loader(), &dimension, None);

    let reopened = Persistence::new(settings(&folder, folder.read_meta().unwrap()), content);
    assert_eq!(reopened.meta.survival.rate, 50);
    assert!(!reopened.meta.survival.thirst);
    assert!(!reopened.meta.survival.temperature);
    let start = reopened.player_start(&dimension, || DVec3::ZERO);
    assert_eq!(start.vitals, Some(saved));
    std::fs::remove_dir_all(saves).unwrap();
}

#[test]
fn experience_and_orbs_come_back() {
    let (saves, folder, meta) = new_world("experience");
    let content = content();
    let dimension = DimensionId("strata:terra".parse().unwrap());
    let mut persistence = Persistence::new(settings(&folder, meta), Arc::clone(&content));
    let body = Body::at(DVec3::new(0.5, 70.0, 0.5));
    let mut game = Game::new(BlockRules::new(&content), 5_000, body, GameMode::Survival);
    game.grant_xp(game.player, 123);
    let orb = strata_core::physics::ItemBody::at(DVec3::new(40.5, 70.0, 0.5), DVec3::ZERO);
    game.restore_orbs(vec![(17, orb, 30)]);
    persistence.save(&game, &mut loader(), &dimension, None);

    let reopened = Persistence::new(settings(&folder, folder.read_meta().unwrap()), content);
    let start = reopened.player_start(&dimension, || DVec3::ZERO);
    assert_eq!(start.experience, 123);
    let orbs = reopened.orbs(&dimension);
    assert_eq!(orbs.len(), 1);
    assert_eq!(
        (orbs[0].0, orbs[0].1.position, orbs[0].2),
        (17, orb.position, 30)
    );
    std::fs::remove_dir_all(saves).unwrap();
}
