//! Sleeping, keeping out of the sun, eating.

#![allow(clippy::unwrap_used)]

use super::mind_tests::{awaken, doing, give_mind, minded, thoughts};
use super::mob_tests::{body, field_with, fill, spawn, state};
use super::tests::{World, block, wait};
use super::vitals_tests::place_body;
use super::*;
use strata_core::mind::Noise;
use strata_protocol::Posture;

const FAR: [f64; 3] = [-12.5, 64.0, -12.5];

fn is_asleep(w: &World, mob: Entity) -> bool {
    let lies = state(w, mob).posture == Posture::Lying;
    assert_eq!(thoughts(w, mob).asleep.is_some(), lies);
    lies
}

/// A cow asleep at night, the player far away.
fn night() -> (World, Entity) {
    let mut w = minded(FAR);
    w.game.daylight = 0.0;
    let cow = spawn(&mut w, "strata:cow", [8.5, 64.0, 8.5]);
    wait(&mut w, 60);
    assert!(is_asleep(&w, cow));
    (w, cow)
}

#[test]
fn it_sleeps_by_night_and_gets_up_by_day() {
    let (mut w, cow) = night();
    let at = body(&w, cow).position;
    wait(&mut w, 400);
    assert!(is_asleep(&w, cow) && state(&w, cow).dormant);
    assert_eq!(body(&w, cow).position, at);
    let thinks = (0..20).filter(|_| {
        wait(&mut w, 1);
        w.game.thinkers().contains(&cow)
    });
    assert_eq!(thinks.count(), 2, "it hardly thinks");
    w.game.daylight = 1.0;
    wait(&mut w, 12);
    assert!(!is_asleep(&w, cow));
    wait(&mut w, 200);
    assert!(!is_asleep(&w, cow));
}

#[test]
fn a_blow_a_noise_or_someone_near_wakes_it_but_not_a_step_far_off() {
    let wakes = |act: &dyn Fn(&mut World, Entity)| {
        let (mut w, cow) = night();
        act(&mut w, cow);
        wait(&mut w, 12);
        !is_asleep(&w, cow)
    };
    let noise = |away: f64, noise: Noise| {
        move |w: &mut World, _: Entity| {
            let at = DVec3::new(8.5, 64.0, 8.5 + away);
            w.game.make_noise(noise, at, w.game.player);
        }
    };
    assert!(!wakes(&|_, _| {}));
    assert!(wakes(&|w, cow| w.game.offend(cow, w.game.player)));
    assert!(wakes(&noise(4.0, Noise::Break)));
    assert!(!wakes(&noise(4.0, Noise::Step)));
    assert!(!wakes(&noise(9.0, Noise::Break)));
    assert!(wakes(&|w, cow| {
        let (sin, cos) = f64::from(state(w, cow).yaw).sin_cos();
        let ahead = body(w, cow).position + DVec3::new(sin, 0.0, -cos) * 2.0;
        place_body(w, ahead);
    }));
}

#[test]
fn some_do_not_sleep_in_the_light() {
    let sleep = "(does: Sleep((light: Some(6))), weight: 50, pause: (3, 3))";
    let mut w = field_with(|content| give_mind(content, "strata:cow", &[sleep]));
    w = awaken(w, FAR);
    w.game.daylight = 0.0;
    let cow = spawn(&mut w, "strata:cow", [8.5, 64.0, 8.5]);
    wait(&mut w, 10);
    assert!(is_asleep(&w, cow));
    fill(&mut w, [9, 64, 8], [9, 64, 8], "strata:torch");
    wait(&mut w, 100);
    assert!(!is_asleep(&w, cow));
}

fn roof(w: &mut World, [x, z]: [i32; 2]) {
    fill(w, [x, 67, z], [x + 3, 67, z + 3], "strata:stone");
}

fn covered(w: &World, mob: Entity) -> bool {
    let at = body(w, mob).position;
    (65..80).any(|y| {
        let pos = BlockPos::new(at.x.floor() as i32, y, at.z.floor() as i32);
        w.loader.block(pos) != Some(BlockId::AIR)
    })
}

#[test]
fn by_day_a_skeleton_goes_under_a_roof_and_strolls_there() {
    let mut w = minded(FAR);
    w.game.set_mode(GameMode::Creative);
    roof(&mut w, [14, 14]);
    let skeleton = spawn(&mut w, "strata:skeleton", [8.5, 64.0, 8.5]);
    wait(&mut w, 300);
    assert!(covered(&w, skeleton), "{}", body(&w, skeleton).position);
    let mut outside = 0;
    for _ in 0..1200 {
        wait(&mut w, 1);
        outside += u32::from(!covered(&w, skeleton));
    }
    assert!(outside < 60, "{outside} ticks in the sun");
}

#[test]
fn a_roof_shut_away_is_given_up_and_the_next_one_taken() {
    let mut w = minded(FAR);
    w.game.set_mode(GameMode::Creative);
    roof(&mut w, [11, 7]);
    fill(&mut w, [10, 64, 6], [15, 67, 11], "strata:stone");
    fill(&mut w, [11, 64, 7], [14, 66, 10], "strata:air");
    roof(&mut w, [2, 18]);
    let skeleton = spawn(&mut w, "strata:skeleton", [7.5, 64.0, 8.5]);
    wait(&mut w, 800);
    assert!(covered(&w, skeleton), "{}", body(&w, skeleton).position);
}

#[test]
fn without_any_shelter_it_goes_about_its_business() {
    let mut w = minded(FAR);
    w.game.set_mode(GameMode::Creative);
    let skeleton = spawn(&mut w, "strata:skeleton", [8.5, 64.0, 8.5]);
    let mut looked = 0;
    for _ in 0..600 {
        wait(&mut w, 1);
        assert_ne!(doing(&w, skeleton), "shade", "it knows of none");
        looked = looked.max(thoughts(&w, skeleton).search.count);
    }
    assert!(looked > 700, "{looked} places");
    assert!(thoughts(&w, skeleton).search.next > 0, "it lets it be");
}

#[test]
fn it_eats_what_grows_then_the_ground_if_the_world_allows() {
    let graze = r#"(does: Eat(blocks: {"strata:tall_grass": "strata:air",
        "strata:grass_block": "strata:dirt"}, lasts: 1), weight: 5)"#;
    for allowed in [true, false] {
        let mut w = field_with(|content| give_mind(content, "strata:cow", &[graze]));
        fill(&mut w, [6, 63, 6], [10, 63, 10], "strata:grass_block");
        fill(&mut w, [8, 64, 7], [8, 64, 7], "strata:tall_grass");
        w = awaken(w, FAR);
        w.game.set_creatures_change_blocks(allowed);
        spawn(&mut w, "strata:cow", [8.5, 64.0, 8.5]);
        let is = |w: &World, [x, y, z]: [i32; 3], name: &str| {
            w.loader.block(BlockPos::new(x, y, z)) == Some(block(&w.content, name))
        };
        wait(&mut w, 25);
        assert_eq!(is(&w, [8, 64, 7], "strata:air"), allowed);
        assert!(is(&w, [8, 63, 7], "strata:grass_block"));
        wait(&mut w, 25);
        assert_eq!(is(&w, [8, 63, 7], "strata:dirt"), allowed);
    }
}

#[test]
fn herds_live_the_same_twice() {
    let run = || {
        let mut w = minded(FAR);
        fill(&mut w, [-5, 63, -5], [20, 63, 20], "strata:grass_block");
        for index in 0..24 {
            let (x, z) = (f64::from(index % 6) * 3.0, f64::from(index / 6) * 4.0);
            spawn(&mut w, "strata:cow", [x, 64.0, z]);
        }
        for tick in 0..900 {
            w.game.daylight = if tick > 500 { 0.0 } else { 1.0 };
            wait(&mut w, 1);
        }
        let places = w.game.ecs.bodies.iter();
        places
            .map(|(entity, body)| (entity, body.position.to_array()))
            .collect::<Vec<_>>()
    };
    assert!(run() == run());
}
