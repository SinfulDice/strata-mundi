//! Lost, put away, beaten: nobody is lost for good nor there twice, and nobody comes back
//! in the middle of a fight.

use super::Absence;
use super::order_tests::{ask, camp, health, notices, pet};
use crate::ecs::Entity;
use crate::game::mob_tests::{body, fill, spawn};
use crate::game::mobs::raise_tests::give;
use crate::game::tests::{World, wait};
use crate::game::vitals_tests::place_body;
use glam::DVec3;
use strata_core::companion::Order;
use strata_core::survival::engine;
use strata_protocol::{CompanionKey, CompanionRequest, GameMode};

fn tame_ones(w: &World) -> Vec<Entity> {
    let mobs = w.game.ecs.mobs.iter();
    mobs.filter(|(_, mob)| mob.rearing.tame)
        .map(|(entity, _)| entity)
        .collect()
}

/// Here, and away.
fn count(w: &World) -> (usize, usize) {
    (tame_ones(w).len(), w.game.saved_companions().len())
}

fn stand(w: &mut World, at: [f64; 3]) {
    place_body(w, DVec3::from(at));
    w.game.ecs.bodies.get_mut(w.game.player).unwrap().on_ground = true;
}

fn apart(w: &World, one: Entity) -> f64 {
    let player = body(w, w.game.player).position;
    body(w, one).position.distance(player)
}

fn whistle(w: &mut World) {
    give(w, "strata:whistle", 1);
    wait(w, 3);
    w.game.companion_request(CompanionRequest::Whistle);
}

#[test]
fn too_far_it_comes_back_beside_its_owner_and_one_told_to_wait_does_not() {
    let mut w = camp();
    let (goes, waits) = (pet(&mut w, 7.5), pet(&mut w, 9.5));
    w.game.ecs.healths.get_mut(goes).unwrap().current = 7.0;
    ask(&mut w, Some(waits), Order::Stay, None);
    stand(&mut w, [-14.5, 64.0, -14.5]);
    wait(&mut w, 45);
    assert_eq!(count(&w), (2, 0));
    let back = tame_ones(&w).into_iter().find(|&one| one != waits).unwrap();
    assert!(
        (1.5..=8.0).contains(&apart(&w, back)),
        "{}",
        apart(&w, back)
    );
    assert!(health(&w, back) < 16.0, "coming back heals nothing");
    assert!(apart(&w, waits) > 20.0);
}

#[test]
fn nobody_comes_back_in_the_middle_of_a_fight_nor_in_the_air() {
    let mut w = camp();
    let wolf = pet(&mut w, 8.5);
    let zombie = spawn(&mut w, "strata:zombie", [-10.5, 64.0, -14.5]);
    w.game.order_mob(zombie, true);
    stand(&mut w, [-14.5, 64.0, -14.5]);
    w.game.thinking = false;
    for _ in 0..6 {
        let player = w.game.player;
        w.game.offend(player, zombie);
        wait(&mut w, 40);
        assert_eq!(tame_ones(&w), [wolf], "still where it was");
    }
    place_body(&mut w, DVec3::new(-14.5, 90.0, -14.5));
    w.game.set_mode(GameMode::Creative);
    w.game.ecs.bodies.get_mut(w.game.player).unwrap().flying = true;
    wait(&mut w, 160);
    assert_eq!(tame_ones(&w), [wolf], "its owner flies");
}

#[test]
fn it_comes_back_neither_in_a_wall_nor_out_of_sight() {
    let mut w = camp();
    pet(&mut w, 8.5);
    // A closet of one block: no room beside them.
    fill(&mut w, [-18, 64, -18], [-11, 67, -11], "strata:stone");
    fill(&mut w, [-15, 64, -15], [-15, 65, -15], "strata:air");
    stand(&mut w, [-14.5, 64.0, -14.5]);
    wait(&mut w, 100);
    assert_eq!(count(&w), (0, 1), "it waits for a place");
    fill(&mut w, [-15, 64, -17], [-15, 65, -12], "strata:air");
    stand(&mut w, [-14.5, 64.0, -14.5]);
    wait(&mut w, 200);
    assert_eq!(count(&w), (1, 0));
    let at = body(&w, tame_ones(&w)[0]).position;
    assert!((-15.0..-14.0).contains(&at.x), "{at}");
}

#[test]
fn a_column_that_goes_away_takes_none_that_goes_along() {
    let mut w = camp();
    let (goes, waits) = (pet(&mut w, 7.5), pet(&mut w, 9.5));
    ask(&mut w, Some(waits), Order::Stay, None);
    stand(&mut w, [-14.5, 64.0, -14.5]);
    for one in [goes, waits] {
        w.game.ecs.bodies.get_mut(one).unwrap().position.x = 5000.5;
    }
    wait(&mut w, 1);
    assert_eq!(count(&w), (0, 1), "one follows, one sleeps with its column");
    wait(&mut w, 45);
    assert_eq!(count(&w), (1, 0));
}

#[test]
fn beaten_it_rests_leaves_nothing_and_comes_back_whole() {
    let mut w = camp();
    let wolf = pet(&mut w, 8.5);
    w.game.hurt(wolf, &engine("attack"), 100.0);
    wait(&mut w, 2);
    assert_eq!(count(&w), (0, 1));
    assert_eq!((w.game.ecs.drops.len(), w.game.ecs.orbs.len()), (0, 0));
    assert!(notices(&mut w).contains(&"companion-beaten".to_owned()));
    let (_, absence) = w.game.saved_companions()[0].clone();
    assert!(matches!(absence, Absence::Resting(11_000..=12_000)));
    whistle(&mut w);
    wait(&mut w, 45);
    assert_eq!(count(&w), (0, 1), "it still rests");
    let saved = w.game.saved_companions();
    w.game.companions.away.clear();
    w.game.restore_companions(
        saved
            .into_iter()
            .map(|(mob, _)| (mob, Absence::Resting(20)))
            .collect(),
    );
    stand(&mut w, [8.5, 64.0, 8.5]);
    wait(&mut w, 65);
    assert_eq!(count(&w), (1, 0));
    assert_eq!(health(&w, tame_ones(&w)[0]), 16.0);
}

#[test]
fn where_the_world_says_so_it_dies() {
    let mut w = camp();
    w.game.set_companions_rest(false);
    let wolf = pet(&mut w, 8.5);
    w.game.hurt(wolf, &engine("attack"), 100.0);
    wait(&mut w, 2);
    assert_eq!(count(&w), (0, 0));
}

#[test]
fn a_whistle_sends_home_and_calls_back_the_very_same() {
    let mut w = camp();
    let wolf = pet(&mut w, 8.5);
    w.game.ecs.healths.get_mut(wolf).unwrap().current = 9.0;
    let away = CompanionRequest::PutAway(CompanionKey::Here(wolf.net()));
    w.game.companion_request(away);
    assert_eq!(count(&w), (1, 0));
    assert_eq!(notices(&mut w).last().unwrap(), "companion-no-whistle");
    give(&mut w, "strata:whistle", 1);
    w.game.companion_request(away);
    w.game.companion_request(away);
    assert_eq!(count(&w), (0, 1), "once only");
    stand(&mut w, [8.5, 64.0, 8.5]);
    wait(&mut w, 65);
    assert_eq!(count(&w), (0, 1), "until called");
    let id = w.game.companions.away[0].id;
    let call = CompanionRequest::Call(CompanionKey::Away(id));
    w.game.companion_request(call);
    w.game.companion_request(call);
    wait(&mut w, 45);
    assert_eq!(count(&w), (1, 0));
    assert_eq!(health(&w, tame_ones(&w)[0]), 9.0);
}

#[test]
fn the_whistle_calls_as_many_as_may_come() {
    let mut w = camp();
    let pets: Vec<Entity> = (0..5).map(|x| pet(&mut w, 5.5 + f64::from(x))).collect();
    ask(&mut w, None, Order::Stay, None);
    give(&mut w, "strata:whistle", 1);
    for &one in &pets[..2] {
        let key = CompanionKey::Here(one.net());
        w.game.companion_request(CompanionRequest::PutAway(key));
    }
    assert_eq!(count(&w), (3, 2));
    whistle(&mut w);
    wait(&mut w, 60);
    assert_eq!(count(&w), (3, 2), "those near come first");
    let first = tame_ones(&w)[0];
    ask(&mut w, Some(first), Order::Stay, None);
    stand(&mut w, [-14.5, 64.0, -14.5]);
    ask(&mut w, Some(first), Order::Stay, None);
    w.game.ecs.bodies.get_mut(first).unwrap().position = DVec3::new(30.5, 64.0, 30.5);
    whistle(&mut w);
    wait(&mut w, 60);
    assert_eq!(count(&w), (4, 1), "one more, called from home");
}
