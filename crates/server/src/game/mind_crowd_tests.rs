//! Many creatures at once, and those that cannot get where they would like to be.

#![allow(clippy::unwrap_used)]

use super::mind_edge_tests::edit_mind;
use super::mind_group_tests::{pack, place};
use super::mind_tests::{awaken, doing, give_mind, minded, thoughts};
use super::mob_tests::{field_with, fill, spawn};
use super::tests::{World, wait};
use super::vitals_tests::place_body;
use super::*;

const FAR: [f64; 3] = [-12.5, 64.0, -12.5];

#[test]
fn a_herd_cut_in_two_by_a_wall_sleeps_all_the_same() {
    let mut w = minded([8.5, 90.0, -14.5]);
    w.game.set_mode(GameMode::Spectator);
    w.game.daylight = 0.0;
    fill(&mut w, [8, 64, -16], [8, 67, 31], "strata:stone");
    let few = [6.5, 10.5].map(|z| spawn(&mut w, "strata:cow", [0.5, 64.0, z]));
    for z in [2.5, 5.5, 8.5, 11.5, 14.5] {
        spawn(&mut w, "strata:cow", [22.5, 64.0, z]);
    }
    wait(&mut w, 400);
    let mut asleep = 0;
    for _ in 0..1200 {
        wait(&mut w, 1);
        let sleeps = |&&cow: &&Entity| thoughts(&w, cow).asleep.is_some();
        asleep += few.iter().filter(sleeps).count();
    }
    assert!(asleep > 1800, "asleep {asleep} ticks out of 2400");
}

#[test]
fn a_step_between_kin_does_not_freeze_them() {
    let mut w = minded(FAR);
    fill(&mut w, [16, 64, 0], [24, 64, 16], "strata:stone");
    let kin = spawn(&mut w, "strata:cow", [18.5, 65.0, 8.5]);
    w.game.order_mob(kin, true);
    let cow = spawn(&mut w, "strata:cow", [5.5, 64.0, 8.5]);
    wait(&mut w, 10);
    assert_eq!(doing(&w, cow), "gather");
    wait(&mut w, 300);
    let gathers = (0..200).filter(|_| {
        wait(&mut w, 1);
        doing(&w, cow) == "gather"
    });
    assert!(gathers.count() < 100);
}

#[test]
fn a_pack_in_a_corridor_does_not_dither() {
    let at = DVec3::new(8.5, 64.0, 4.5);
    let mut w = pack(at.to_array());
    for x in [7, 9] {
        fill(&mut w, [x, 64, -16], [x, 67, 31], "strata:stone");
    }
    let hunters = [16.5, 19.5].map(|z| spawn(&mut w, "strata:cow", [8.5, 64.0, z]));
    let side = |w: &World| {
        hunters.map(|mob| {
            let moves = thoughts(w, mob).moves.as_ref();
            moves.is_some_and(|doing| doing.plan.place.is_some())
        })
    };
    let (mut last, mut turns, mut aside) = (side(&w), 0, 0);
    for tick in 0..500 {
        wait(&mut w, 1);
        place_body(&mut w, at);
        if tick < 100 {
            continue;
        }
        let now = side(&w);
        turns += now.iter().zip(&last).filter(|(a, b)| a != b).count();
        last = now;
        aside += now.iter().filter(|&&aside| aside).count();
    }
    assert!(aside < 250, "{aside} ticks out of 800 against the walls");
    assert!(turns <= 24, "{turns} changes of mind in 20 seconds");
    let near = hunters.map(|mob| place(&w, mob).distance(at));
    assert!(near[0].min(near[1]) < 1.6, "{near:?}");
}

#[test]
fn a_hundred_zombies_without_any_shade_do_not_stand_and_wait() {
    let mut w = minded(FAR);
    w.game.set_mode(GameMode::Spectator);
    let zombies: Vec<Entity> = (0..100)
        .map(|index| {
            let (x, z) = (f64::from(index % 10) * 3.0, f64::from(index / 10) * 3.0);
            spawn(&mut w, "strata:zombie", [x + 0.5, 64.0, z + 0.5])
        })
        .collect();
    let start: Vec<DVec3> = zombies.iter().map(|&mob| place(&w, mob)).collect();
    let mut left = vec![false; zombies.len()];
    for _ in 0..200 {
        wait(&mut w, 1);
        for (index, &mob) in zombies.iter().enumerate() {
            left[index] |= place(&w, mob).distance(start[index]) > 1.0;
        }
    }
    let still = left.iter().filter(|left| !**left).count();
    assert!(still < 10, "{still} have not moved in ten seconds");
}

#[test]
fn a_hunter_keeps_after_the_one_it_chose() {
    let mut w = field_with(|content| {
        let zombie = content.entities.key(&"strata:zombie".parse().unwrap());
        let hunt = "(does: Hunt(whom: [Prey], search: 3), weight: 5)";
        give_mind(content, "strata:cow", &[hunt]);
        edit_mind(content, "strata:cow", |mind| {
            let prey = strata_core::mind::Bonds {
                prey: true,
                ..Default::default()
            };
            mind.others.insert(zombie.unwrap(), prey);
        });
    });
    w = awaken(w, FAR);
    let prey = |w: &mut World, x: f64| {
        let zombie = spawn(w, "strata:zombie", [x, 64.0, 0.5]);
        w.game.order_mob(zombie, true);
        zombie
    };
    let first = prey(&mut w, 12.5);
    let hunter = spawn(&mut w, "strata:cow", [8.5, 64.0, 12.5]);
    wait(&mut w, 6);
    let nearer = prey(&mut w, 8.5);
    wait(&mut w, 10);
    assert!(thoughts(&w, hunter).of(nearer).is_some());
    let moves = thoughts(&w, hunter).moves.as_ref().unwrap();
    assert_eq!(moves.plan.whom, Some(first));
}

#[test]
fn a_herd_does_not_count_its_kin_all_at_once() {
    let mut w = minded(FAR);
    let cows: Vec<Entity> = (0..40)
        .map(|index| {
            let (x, z) = (f64::from(index % 8) * 2.0, f64::from(index / 8) * 2.0);
            spawn(&mut w, "strata:cow", [x + 0.5, 64.0, z + 0.5])
        })
        .collect();
    wait(&mut w, 60);
    let mut turns: Vec<u64> = (cows.iter())
        .map(|&cow| thoughts(&w, cow).count_next)
        .collect();
    turns.sort_unstable();
    let most = turns.chunk_by(|a, b| a == b).map(<[u64]>::len).max();
    assert!(most.unwrap() <= 4, "{turns:?}");
}

#[test]
fn ways_out_of_the_lava_are_looked_for_a_few_at_a_time_and_all_get_theirs() {
    let mut w = minded(FAR);
    fill(&mut w, [0, 63, 0], [20, 63, 12], "strata:lava");
    let cows: Vec<Entity> = (0..60)
        .map(|index| {
            let (x, z) = (f64::from(index % 10) * 2.0, f64::from(index / 10) * 2.0);
            spawn(&mut w, "strata:cow", [x + 0.5, 63.2, z + 0.5])
        })
        .collect();
    let knows = |w: &World, cow: Entity| {
        let moves = w.game.ecs.thoughts.get(cow).and_then(|t| t.moves.as_ref());
        moves.is_some_and(|doing| doing.plan.place.is_some())
    };
    let mut told = Vec::new();
    for _ in 0..40 {
        for &cow in &cows {
            if let Some(health) = w.game.ecs.healths.get_mut(cow) {
                health.current = health.max;
            }
        }
        wait(&mut w, 1);
        let before = told.len();
        for &cow in &cows {
            if knows(&w, cow) && !told.contains(&cow) {
                told.push(cow);
            }
        }
        let new = told.len() - before;
        assert!(new <= 8, "{new} searches in a tick");
    }
    assert_eq!(told.len(), cows.len(), "all know a way");
}
