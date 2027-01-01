//! The spider of the pack: over walls, but not through a shut house.

use crate::ecs::{Entity, Travel};
use crate::game::mind_tests::{doing, minded};
use crate::game::mob_path_tests::{arrival, go};
use crate::game::mob_tests::{body, field, fill, spawn, state};
use crate::game::tests::{World, wait};
use crate::game::vitals_tests::{health, set_health};
use crate::game::*;
use strata_protocol::Posture;

/// The player at night in a house of stone four high; what is outside.
fn besieged(edit: impl Fn(&mut World)) -> (World, Vec<Entity>) {
    let mut w = minded([4.5, 64.0, 4.5]);
    w.game.daylight = 0.0;
    fill(&mut w, [0, 64, 0], [8, 67, 8], "strata:stone");
    fill(&mut w, [1, 64, 1], [7, 66, 7], "strata:air");
    edit(&mut w);
    let around = [[12.5, 64.0, 4.5], [-4.5, 64.0, 6.5], [4.5, 64.0, 13.5]];
    let spiders = around.map(|at| spawn(&mut w, "strata:spider", at)).to_vec();
    (w, spiders)
}

fn is_inside(w: &World, spider: &Entity) -> bool {
    let at = body(w, *spider).position;
    (1.0..8.0).contains(&at.x) && (1.0..8.0).contains(&at.z) && at.y < 66.9
}

/// The player walks about, heard; whether one of them came in, and what it cost.
fn siege(w: &mut World, spiders: &[Entity], ticks: u32) -> (bool, f32) {
    let (mut entered, mut lost) = (false, 0.0);
    for tick in 0..ticks {
        if tick % 20 == 0 {
            let at = body(w, w.game.player).position;
            w.game
                .make_noise(strata_core::mind::Noise::Run, at, w.game.player);
        }
        set_health(w, 20.0);
        wait(w, 1);
        lost += 20.0 - health(w);
        entered |= spiders.iter().any(|spider| is_inside(w, spider));
    }
    (entered, lost)
}

#[test]
fn a_shut_house_is_a_refuge_and_an_open_roof_is_not() {
    let (mut w, spiders) = besieged(|w| {
        fill(w, [8, 64, 4], [8, 64, 4], "strata:oak_door__west");
        fill(w, [8, 65, 4], [8, 65, 4], "strata:oak_door__west_upper");
        fill(w, [8, 66, 2], [8, 66, 2], "strata:glass");
    });
    let mut highest = 0.0_f64;
    for _ in 0..8 {
        let (entered, lost) = siege(&mut w, &spiders, 200);
        assert_eq!((entered, lost), (false, 0.0));
        let heights = spiders.iter().map(|&spider| body(&w, spider).position.y);
        highest = heights.fold(highest, f64::max);
    }
    assert!(highest > 67.9, "on the roof, over their prey: {highest}");

    let hole = |w: &mut World| fill(w, [2, 67, 2], [2, 67, 2], "strata:air");
    let (mut w, spiders) = besieged(hole);
    let (entered, lost) = siege(&mut w, &spiders, 800);
    assert!(entered && lost > 0.0, "{entered} {lost}");
}

#[test]
fn a_window_without_glass_lets_it_in() {
    let (mut w, spiders) = besieged(|w| fill(w, [8, 66, 2], [8, 66, 2], "strata:air"));
    assert!(siege(&mut w, &spiders, 800).0);
}

#[test]
fn it_goes_over_a_high_wall_and_down_the_other_side_unhurt() {
    let mut w = field();
    fill(&mut w, [6, 64, -16], [7, 71, 31], "strata:stone");
    let spider = spawn(&mut w, "strata:spider", [2.5, 64.0, 2.5]);
    go(&mut w, spider, [12.5, 64.0, 2.5]);
    let mut climbed = 0;
    for _ in 0..600 {
        wait(&mut w, 1);
        climbed += u32::from(state(&w, spider).posture == Posture::Climbing);
    }
    let at = body(&w, spider).position;
    assert!(at.x > 11.0 && at.y == 64.0, "{at}");
    assert!((60..260).contains(&climbed), "up and down: {climbed} ticks");
    let health = w.game.ecs.healths.get(spider).unwrap();
    assert_eq!(health.current, health.max);
    // The body turned to the wall, not to where it went.
    assert_eq!(arrival(&mut w, spider, 1), crate::ecs::Travel::Arrived);
}

#[test]
fn eaves_stop_it() {
    let mut w = field();
    fill(&mut w, [6, 64, 2], [10, 69, 6], "strata:stone");
    let up = |w: &mut World| {
        let spider = spawn(w, "strata:spider", [2.5, 64.0, 4.5]);
        go(w, spider, [8.5, 70.0, 4.5]);
        arrival(w, spider, 600);
        let y = body(w, spider).position.y;
        w.game.remove_mob(spider);
        y
    };
    assert!(up(&mut w) >= 70.0);
    fill(&mut w, [5, 69, 1], [11, 69, 7], "strata:stone");
    assert!(up(&mut w) < 69.0);
}

#[test]
fn it_holds_on_still_and_a_blow_makes_it_let_go() {
    let mut w = field();
    fill(&mut w, [6, 64, 2], [6, 74, 6], "strata:stone");
    let spider = spawn(&mut w, "strata:spider", [5.5, 70.0, 4.5]);
    wait(&mut w, 60);
    assert!(body(&w, spider).position.y > 69.5);
    assert_eq!(state(&w, spider).posture, Posture::Climbing);
    w.game.mob_struck(spider, DVec3::new(-0.45, 0.1, 0.0));
    wait(&mut w, 40);
    assert_eq!(body(&w, spider).position.y, 64.0);
    // Without its wall, it falls.
    let spider = spawn(&mut w, "strata:spider", [5.5, 70.0, 4.5]);
    wait(&mut w, 40);
    fill(&mut w, [6, 64, 2], [6, 74, 6], "strata:air");
    wait(&mut w, 40);
    assert_eq!(body(&w, spider).position.y, 64.0);
}

#[test]
fn by_day_it_minds_its_own_business_until_struck() {
    let near = |daylight: f32| {
        let mut w = minded([8.5, 64.0, 4.5]);
        w.game.daylight = daylight;
        let spider = spawn(&mut w, "strata:spider", [8.5, 64.0, 8.5]);
        let mut lost = 0.0;
        for _ in 0..200 {
            set_health(&mut w, 20.0);
            wait(&mut w, 1);
            lost += 20.0 - health(&w);
        }
        (w, spider, lost)
    };
    assert!(near(0.0).2 > 0.0, "by night");
    let (mut w, spider, lost) = near(1.0);
    assert_eq!(lost, 0.0, "by day");
    w.game.offend(spider, w.game.player);
    wait(&mut w, 4);
    assert_eq!(doing(&w, spider), "chase_off");
}

/// A ledge five blocks up, and nothing to go up by but this, away from any wall.
#[test]
fn it_goes_up_a_rope_or_a_ladder_that_hangs_from_no_wall() {
    for name in ["strata:rope", "strata:folding_ladder_rung"] {
        let mut w = field();
        fill(&mut w, [6, 69, 6], [12, 69, 12], "strata:stone");
        fill(&mut w, [9, 64, 9], [9, 69, 9], name);
        let spider = spawn(&mut w, "strata:spider", [3.5, 64.0, 9.5]);
        go(&mut w, spider, [7.5, 70.0, 7.5]);
        assert_eq!(arrival(&mut w, spider, 600), Travel::Arrived, "{name}");
    }
}
