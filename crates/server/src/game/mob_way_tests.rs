//! Ways that change, searches that wait, are cancelled or run on other threads.

#![allow(clippy::unwrap_used)]

use super::mob_path_tests::{arrival, go};
use super::mob_tests::{body, field, fill, spawn};
use super::tests::{World, wait};
use super::*;
use crate::ecs::{Aim, Travel};
use std::sync::Arc;
use std::sync::atomic::Ordering;
use strata_core::coords::ColumnPos;
use strata_protocol::{ServerMessage, TravelView};

/// A room whose only way out is at (8, 64, 4), two blocks high; a creature inside.
fn room(name: &str) -> (World, Entity) {
    let mut w = field();
    fill(&mut w, [0, 64, 0], [8, 67, 8], "strata:stone");
    fill(&mut w, [1, 64, 1], [7, 67, 7], "strata:air");
    fill(&mut w, [8, 64, 4], [8, 65, 4], "strata:air");
    let mob = spawn(&mut w, name, [2.5, 64.0, 4.5]);
    go(&mut w, mob, [14.5, 64.0, 4.5]);
    (w, mob)
}

fn door(w: &mut World, open: &str) {
    let name = format!("strata:oak_door__west{open}");
    fill(w, [8, 64, 4], [8, 64, 4], &name);
    fill(w, [8, 65, 4], [8, 65, 4], &format!("{name}_upper"));
}

#[test]
fn a_door_shut_on_the_way_stops_it_until_it_opens() {
    let (mut w, zombie) = room("strata:zombie");
    door(&mut w, "_open");
    wait(&mut w, 30);
    assert_eq!(w.game.mob_travel(zombie), Travel::Going);
    door(&mut w, "");
    assert_eq!(arrival(&mut w, zombie, 200), Travel::Partial);
    assert!(body(&w, zombie).position.x < 8.0);
    door(&mut w, "_open");
    wait(&mut w, 30);
    assert_eq!(w.game.mob_travel(zombie), Travel::Going, "it noticed");
    assert_eq!(arrival(&mut w, zombie, 300), Travel::Arrived);
}

#[test]
fn who_can_opens_the_door() {
    let (mut w, guest) = room("test:guest");
    door(&mut w, "");
    assert_eq!(arrival(&mut w, guest, 400), Travel::Arrived);
    let leaf = |y| w.loader.block(BlockPos::new(8, y, 4)).unwrap();
    let open = |block| w.game.rules.form(block).unwrap().is_open();
    assert!(open(leaf(64)) && open(leaf(65)));
}

#[test]
fn a_block_put_across_is_gone_around() {
    let mut w = field();
    let cow = spawn(&mut w, "strata:cow", [1.5, 64.0, 8.5]);
    go(&mut w, cow, [14.5, 64.0, 8.5]);
    wait(&mut w, 40);
    fill(&mut w, [7, 64, 6], [7, 65, 10], "strata:stone");
    assert_eq!(arrival(&mut w, cow, 600), Travel::Arrived);
    // And a hole dug under its feet's way.
    go(&mut w, cow, [1.5, 64.0, 14.5]);
    wait(&mut w, 10);
    fill(&mut w, [5, 51, 9], [6, 63, 15], "strata:air");
    assert_eq!(arrival(&mut w, cow, 600), Travel::Arrived);
    let health = w.game.ecs.healths.get(cow).unwrap();
    assert_eq!(health.current, health.max);
}

#[test]
fn a_place_not_loaded_is_approached_and_waited_for() {
    let mut w = field();
    let cow = spawn(&mut w, "strata:cow", [22.5, 64.0, 8.5]);
    go(&mut w, cow, [45.5, 64.0, 8.5]);
    assert_eq!(arrival(&mut w, cow, 400), Travel::Partial);
    let at = body(&w, cow).position;
    assert!((29.0..32.0).contains(&at.x) && at.y == 64.0, "{at}");
    // The ground arrives: it notices without waiting for its next try.
    w.game.ecs.trips.get_mut(cow).unwrap().not_before = u64::MAX;
    for (x, z) in (1..=3).flat_map(|x| (-1..=1).map(move |z| (x, z))) {
        let mut column = w.loader.column(ColumnPos { x: 0, z: 0 }).unwrap().clone();
        column.pos = ColumnPos { x, z };
        w.loader.insert(column);
    }
    assert_eq!(arrival(&mut w, cow, 1), Travel::Partial);
    wait(&mut w, 40);
    assert_eq!(arrival(&mut w, cow, 400), Travel::Arrived);
}

#[test]
fn a_creature_gone_or_stopped_cancels_its_search() {
    let mut w = field();
    let cows = [4.5, 8.5].map(|x| spawn(&mut w, "strata:cow", [x, 64.0, 8.5]));
    for cow in cows {
        go(&mut w, cow, [25.5, 64.0, 8.5]);
    }
    wait(&mut w, 2);
    let ticket = |w: &World, cow| {
        let trip = w.game.ecs.trips.get(cow)?;
        Some(Arc::clone(&trip.search.as_ref()?.cancelled))
    };
    let tickets = cows.map(|cow| ticket(&w, cow).unwrap());
    w.game.mob_stop(cows[0]);
    w.game.ecs.despawn(cows[1]);
    assert!(tickets.iter().all(|ticket| ticket.load(Ordering::Relaxed)));
    wait(&mut w, 5);
    assert_eq!(w.game.mob_travel(cows[0]), Travel::Idle);
    assert_eq!(body(&w, cows[0]).position.x, 4.5);
    assert_eq!(w.game.paths.loads().1, 0);
}

#[test]
fn a_crowd_waits_its_turn_and_shares_the_ways_found() {
    let mut w = field();
    let herd: Vec<Entity> = (0..60)
        .map(|i| {
            let (x, z) = (f64::from(i % 10), f64::from(i / 10));
            spawn(&mut w, "strata:cow", [x + 0.5, 64.0, z * 2.0 + 0.5])
        })
        .collect();
    for (index, &cow) in herd.iter().enumerate() {
        go(&mut w, cow, [27.5, 64.0, 2.5 + (index / 30) as f64 * 20.0]);
    }
    let mut searched = 0;
    for _ in 0..60 {
        w.game.paths.inline = true;
        wait(&mut w, 1);
        let (_, out, known) = w.game.paths.loads();
        assert!(out <= 8 && known <= 32, "{out} {known}");
        searched += out;
    }
    let going = |&cow: &Entity| w.game.mob_travel(cow) == Travel::Going;
    assert!(herd.iter().all(going), "everyone got an answer");
    assert!(
        searched < 40,
        "{searched} searches for 60 cows and 2 places"
    );
}

#[test]
fn on_the_other_threads_it_gets_there_too() {
    let mut w = field();
    w.game.paths.inline = false;
    fill(&mut w, [8, 64, 2], [8, 66, 13], "strata:stone");
    let mobs = [4.5, 8.5, 12.5].map(|z| spawn(&mut w, "strata:zombie", [3.5, 64.0, z]));
    for (index, mob) in mobs.into_iter().enumerate() {
        go(&mut w, mob, [14.5, 64.0, 4.5 + 4.0 * index as f64]);
    }
    for _ in 0..600 {
        wait(&mut w, 1);
        std::thread::sleep(std::time::Duration::from_millis(1));
    }
    for mob in mobs {
        assert_eq!(w.game.mob_travel(mob), Travel::Arrived);
    }
}

#[test]
fn the_ways_are_told_only_to_who_asks() {
    let mut w = field();
    let cow = spawn(&mut w, "strata:cow", [2.5, 64.0, 8.5]);
    w.game.set_view_distance(8);
    let paths = |w: &mut World| -> Vec<_> {
        let messages = w.game.take_messages().into_iter();
        messages
            .filter_map(|message| match message {
                ServerMessage::CreaturePath { id, path } if id == cow.net() => Some(path),
                _ => None,
            })
            .collect()
    };
    go(&mut w, cow, [12.5, 64.0, 8.5]);
    wait(&mut w, 10);
    assert!(paths(&mut w).is_empty());
    w.game.watch_creatures(true);
    wait(&mut w, 10);
    let told = paths(&mut w);
    assert_eq!(told.len(), 1, "once, as nothing changes");
    let view = told[0].clone().unwrap();
    assert_eq!((view.state, view.complete), (TravelView::Going, true));
    assert_eq!(view.points, [[12.5, 64.0, 8.5]]);
    w.game.mob_stop(cow);
    wait(&mut w, 4);
    assert_eq!(paths(&mut w), [None]);
}

#[test]
fn a_known_way_is_not_joined_across_lava() {
    let mut w = field();
    fill(&mut w, [14, 63, 3], [17, 63, 8], "strata:lava");
    fill(&mut w, [10, 64, 4], [10, 64, 4], "strata:stone_slab");
    let zombies =
        [[2.5, 64.0, 1.5], [10.5, 64.5, 4.5]].map(|at| spawn(&mut w, "strata:zombie", at));
    for zombie in zombies {
        go(&mut w, zombie, [25.5, 64.0, 1.5]);
        wait(&mut w, 2);
    }
    for zombie in zombies {
        assert_eq!(arrival(&mut w, zombie, 500), Travel::Arrived);
        let health = w.game.ecs.healths.get(zombie).unwrap();
        assert_eq!(health.current, health.max, "it burnt");
    }
}

#[test]
fn past_troubles_are_forgotten_once_it_gets_on() {
    let mut w = field();
    let cow = spawn(&mut w, "strata:cow", [1.5, 64.0, 8.5]);
    go(&mut w, cow, [25.5, 64.0, 8.5]);
    wait(&mut w, 3);
    w.game.ecs.trips.get_mut(cow).unwrap().failures = 3;
    wait(&mut w, 80);
    assert_eq!(w.game.mob_travel(cow), Travel::Going);
    assert_eq!(w.game.ecs.trips.get(cow).unwrap().failures, 0);
}

#[test]
fn it_never_waits_long_before_trying_again_after_someone_out_of_reach() {
    let mut w = field();
    fill(&mut w, [12, 64, 6], [16, 68, 10], "strata:stone");
    fill(&mut w, [13, 64, 7], [15, 67, 9], "strata:air");
    let prey = spawn(&mut w, "strata:cow", [14.5, 64.0, 8.5]);
    let zombie = spawn(&mut w, "strata:zombie", [6.5, 64.0, 8.5]);
    let aim = Aim::Entity {
        entity: prey,
        within: 1.0,
    };
    w.game.mob_go(zombie, aim, true);
    let mut longest = 0;
    for _ in 0..1200 {
        wait(&mut w, 1);
        let trip = w.game.ecs.trips.get(zombie).unwrap();
        longest = longest.max(trip.not_before.saturating_sub(w.game.tick));
    }
    assert!((60..=120).contains(&longest), "{longest}");
}

#[test]
fn a_way_found_too_late_is_taken_from_where_it_is_by_then() {
    let mut w = field();
    let cow = spawn(&mut w, "strata:cow", [1.5, 64.0, 8.5]);
    go(&mut w, cow, [25.5, 64.0, 8.5]);
    wait(&mut w, 2);
    let shove = |w: &mut World, by: DVec3| {
        w.game.ecs.bodies.get_mut(cow).unwrap().position += by;
        wait(w, 4);
        let trip = w.game.ecs.trips.get(cow).unwrap();
        assert_eq!((trip.state, trip.failures), (Travel::Going, 0), "{by}");
    };
    shove(&mut w, DVec3::new(2.0, 0.0, 4.0));
    let start = body(&w, cow).position;
    assert_eq!(arrival(&mut w, cow, 600), Travel::Arrived);
    assert!(start.z > 12.0);
}

#[test]
fn minds_are_told_near_the_player_to_who_may_cheat() {
    let mut w = field();
    w.game.thinking = true;
    let cow = spawn(&mut w, "strata:cow", [-8.5, 64.0, -8.5]);
    let far = spawn(&mut w, "strata:cow", [30.5, 64.0, 30.5]);
    w.game.set_view_distance(8);
    let minds = |w: &mut World| -> Vec<_> {
        let messages = w.game.take_messages().into_iter();
        messages
            .filter_map(|message| match message {
                ServerMessage::CreatureMind { id, mind } => Some((id, mind)),
                _ => None,
            })
            .collect()
    };
    w.game.set_mode(GameMode::Survival);
    w.game.watch_creatures(true);
    let refused = ServerMessage::WatchingCreatures(false);
    assert!(w.game.take_messages().contains(&refused));
    wait(&mut w, 8);
    assert!(minds(&mut w).is_empty());
    w.game.set_commands_allowed(true);
    w.game.watch_creatures(true);
    wait(&mut w, 8);
    let told = minds(&mut w);
    let (_, mind) = told.iter().find(|(id, _)| *id == cow.net()).unwrap();
    let mind = mind.as_ref().unwrap();
    assert!(mind.moves.is_some() && mind.health == [10.0, 10.0]);
    assert!(told.iter().all(|(id, _)| *id != far.net()));
    w.game.remove_mob(cow);
    wait(&mut w, 4);
    assert!(minds(&mut w).contains(&(cow.net(), None)));
    w.game.set_commands_allowed(false);
    wait(&mut w, 1);
    assert!(w.game.take_messages().contains(&refused), "no longer");
}
