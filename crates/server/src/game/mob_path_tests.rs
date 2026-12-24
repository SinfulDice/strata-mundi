//! Creatures find their way and follow it with the real physics, over the real blocks.

#![allow(clippy::unwrap_used)]

use super::mob_tests::{body, field, fill, spawn, state};
use super::tests::{World, wait};
use super::*;
use crate::ecs::{Aim, Travel};

pub(super) fn go(w: &mut World, mob: Entity, at: [f64; 3]) {
    let at = DVec3::from(at);
    w.game.mob_go(mob, Aim::Place { at, within: 0.5 }, false);
}

/// Waits until it stops travelling, `most` ticks at most; how it ended.
pub(super) fn arrival(w: &mut World, mob: Entity, most: u32) -> Travel {
    for _ in 0..most {
        wait(w, 1);
        let state = w.game.mob_travel(mob);
        if !matches!(state, Travel::Searching | Travel::Going) {
            return state;
        }
    }
    w.game.mob_travel(mob)
}

/// Sends `name` from x = 1 to x = 14 along the lane z = 0 to 2, `edit` having put things in
/// between; where it ends, and how.
fn cross(name: &str, edit: impl Fn(&mut World)) -> (Travel, DVec3) {
    let mut w = field();
    let start = [1.5, 64.0, 1.5];
    for z in [-1, 3] {
        fill(&mut w, [-2, 64, z], [16, 68, z], "strata:stone");
    }
    for x in [-2, 16] {
        fill(&mut w, [x, 64, -1], [x, 68, 3], "strata:stone");
    }
    edit(&mut w);
    let mob = spawn(&mut w, name, start);
    go(&mut w, mob, [14.5, 64.0, 1.5]);
    let end = arrival(&mut w, mob, 600);
    let health = w.game.ecs.healths.get(mob).unwrap();
    assert_eq!(health.current, health.max, "{name} got hurt");
    (end, body(&w, mob).position)
}

/// A bar across the lane at x = 8.
fn bar(w: &mut World, y: i32, name: &str) {
    fill(w, [8, y, 0], [8, y, 2], name);
}

#[test]
fn a_zombie_walks_around_an_obstacle_to_the_player() {
    let mut w = field();
    // A pocket open towards the zombie: straight on is a dead end.
    fill(&mut w, [10, 64, 2], [10, 66, 14], "strata:stone");
    fill(&mut w, [5, 64, 2], [10, 66, 2], "strata:stone");
    fill(&mut w, [5, 64, 14], [10, 66, 14], "strata:stone");
    super::vitals_tests::place_body(&mut w, DVec3::new(13.5, 64.0, 8.5));
    let zombie = spawn(&mut w, "strata:zombie", [7.5, 64.0, 8.5]);
    let player = w.game.player;
    let aim = Aim::Entity {
        entity: player,
        within: 1.5,
    };
    w.game.mob_go(zombie, aim, true);
    let (mut gone, mut at) = (0.0, body(&w, zombie).position);
    for _ in 0..400 {
        // Asked again at every thought, as a mind will.
        w.game.mob_go(zombie, aim, true);
        wait(&mut w, 1);
        gone += body(&w, zombie).position.distance(at);
        at = body(&w, zombie).position;
        if w.game.mob_travel(zombie) == Travel::Arrived {
            break;
        }
    }
    assert_eq!(w.game.mob_travel(zombie), Travel::Arrived);
    let to_player = at.distance(w.game.player_body().unwrap().position);
    assert!(to_player <= 1.6, "{to_player}");
    // Out of the pocket, around it and back: 21 blocks at the shortest.
    assert!(gone < 25.0, "no going back and forth: {gone}");
}

#[test]
fn it_crosses_what_it_can_walk_on_or_over() {
    let arrives = |name: &str, what: &str, edit: &dyn Fn(&mut World)| {
        let (end, at) = cross(name, edit);
        assert_eq!(end, Travel::Arrived, "{name}, {what}: {at}");
        assert!(at.x > 13.7, "{name}, {what}: {at}");
    };
    for name in ["strata:cow", "strata:zombie", "test:spider"] {
        arrives(name, "nothing", &|_| {});
        arrives(name, "a block", &|w| bar(w, 64, "strata:stone"));
        arrives(name, "a slab", &|w| bar(w, 64, "strata:stone_slab"));
        arrives(name, "a pit", &|w| {
            fill(w, [6, 61, 0], [6, 63, 2], "strata:air");
            fill(w, [7, 62, 0], [7, 63, 2], "strata:air");
            fill(w, [8, 63, 0], [8, 63, 2], "strata:air");
        });
        arrives(name, "stairs", &|w| {
            bar(w, 64, "strata:stone_stairs__east");
            fill(w, [9, 64, 0], [11, 64, 2], "strata:stone");
        });
    }
    let deep = |w: &mut World| fill(w, [5, 60, 0], [10, 63, 2], "strata:water");
    for name in ["strata:cow", "strata:zombie", "test:bat"] {
        arrives(name, "deep water", &deep);
    }
    arrives("test:bat", "a high wall", &|w| {
        fill(w, [8, 64, 0], [8, 67, 2], "strata:stone");
        fill(w, [-1, 70, -1], [16, 70, 3], "strata:stone");
    });
}

#[test]
fn it_stops_as_near_as_it_can_before_what_it_cannot_cross() {
    let stops = |name: &str, what: &str, edit: &dyn Fn(&mut World)| {
        let (end, at) = cross(name, edit);
        assert_eq!(end, Travel::Partial, "{name}, {what}: {at}");
        assert!((5.0..8.0).contains(&at.x), "{name}, {what}: {at}");
    };
    for name in ["strata:cow", "strata:zombie"] {
        for block in ["strata:oak_fence", "strata:oak_fence_gate"] {
            stops(name, block, &|w| bar(w, 64, block));
        }
        stops(name, "lava", &|w| bar(w, 63, "strata:lava"));
        stops(name, "a deep pit", &|w| {
            fill(w, [8, 51, 0], [9, 63, 2], "strata:air");
        });
        stops(name, "two blocks", &|w| {
            bar(w, 64, "strata:stone");
            bar(w, 65, "strata:stone");
        });
    }
}

#[test]
fn it_goes_through_one_safe_place_between_lava_and_fire() {
    for name in ["strata:cow", "strata:zombie", "test:spider"] {
        let (end, _) = cross(name, |w| {
            bar(w, 63, "strata:lava");
            let safe = if name == "test:spider" {
                [8, 63, 0]
            } else {
                [8, 63, 1]
            };
            fill(w, safe, [8, 63, 1], "strata:stone");
        });
        assert_eq!(end, Travel::Arrived, "{name}");
    }
}

#[test]
fn a_spider_climbs_a_wall_and_a_guest_a_ladder() {
    let tower = |w: &mut World| {
        fill(w, [8, 64, 0], [16, 67, 2], "strata:stone");
    };
    for name in ["test:spider", "test:guest"] {
        let mut w = field();
        tower(&mut w);
        fill(&mut w, [7, 64, 1], [7, 67, 1], "strata:oak_ladder__east");
        let mob = spawn(&mut w, name, [2.5, 64.0, 1.5]);
        go(&mut w, mob, [12.0, 68.0, 1.5]);
        assert_eq!(arrival(&mut w, mob, 400), Travel::Arrived, "{name}");
        assert!((body(&w, mob).position.y - 68.0).abs() < 1e-3);
        go(&mut w, mob, [2.5, 64.0, 1.5]);
        let down = arrival(&mut w, mob, 400);
        // The wall is too high to fall from, but the ladder is there for both.
        assert_eq!(down, Travel::Arrived, "{name}");
    }
}

#[test]
fn a_fish_swims_around_a_wall_under_water() {
    let mut w = field();
    fill(&mut w, [0, 54, 0], [14, 63, 4], "strata:water");
    fill(&mut w, [7, 56, 0], [7, 63, 4], "strata:stone");
    let fish = spawn(&mut w, "test:fish", [2.5, 62.0, 2.5]);
    go(&mut w, fish, [12.5, 62.0, 2.5]);
    for _ in 0..160 {
        wait(&mut w, 1);
        eprintln!(
            "{:?} {:?} {:?}",
            body(&w, fish).position,
            body(&w, fish).velocity,
            w.game.ecs.intents.get(fish)
        );
    }
    assert_eq!(arrival(&mut w, fish, 400), Travel::Arrived);
    assert!(body(&w, fish).position.x > 11.5);
    go(&mut w, fish, [20.5, 64.0, 2.5]);
    assert_eq!(arrival(&mut w, fish, 400), Travel::Partial);
}

#[test]
fn it_flees_and_follows_who_moves() {
    let mut w = field();
    let cow = spawn(&mut w, "strata:cow", [8.5, 64.0, 8.5]);
    let from = DVec3::new(10.5, 64.0, 8.5);
    let aim = Aim::Away {
        from,
        distance: 10.0,
    };
    w.game.mob_go(cow, aim, true);
    assert_eq!(arrival(&mut w, cow, 200), Travel::Arrived);
    assert!(body(&w, cow).position.distance(from) >= 9.9);

    let zombie = spawn(&mut w, "strata:zombie", [2.5, 64.0, 2.5]);
    let aim = Aim::Entity {
        entity: cow,
        within: 1.5,
    };
    w.game.mob_go(zombie, aim, false);
    assert_eq!(arrival(&mut w, zombie, 400), Travel::Arrived);
    go(&mut w, cow, [28.5, 64.0, 28.5]);
    wait(&mut w, 700);
    let apart = body(&w, cow).position.distance(body(&w, zombie).position);
    assert!(apart < 2.5, "it followed: {apart}");
    w.game.remove_mob(cow);
    wait(&mut w, 2);
    assert_eq!(w.game.mob_travel(zombie), Travel::Lost);
    assert_eq!(
        state(&w, zombie).posture,
        strata_protocol::Posture::Standing
    );
}
