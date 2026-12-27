//! Creatures left behind, out of the light they like or with their land gone.

#![allow(clippy::unwrap_used)]

use super::mob_tests::spawn;
use super::spawn_tests::{flat, land, places};
use super::tests::{World, block, wait};
use super::*;
use crate::save::SavedValue;
use strata_core::coords::ColumnPos;

fn mark(w: &mut World, mob: Entity, name: &str) {
    let mob = w.game.ecs.mobs.get_mut(mob).unwrap();
    let value = SavedValue::Text("Viator".into());
    mob.data.0.insert(name.parse().unwrap(), value);
}

#[test]
fn those_left_behind_vanish_unless_someone_cares() {
    let mut w = land(|_| {});
    w.game.set_creature_limit(0);
    let zombie = |w: &mut World, x: f64| spawn(w, "strata:zombie", [x, 64.0, -7.5]);
    let near = zombie(&mut w, 40.5);
    let left = [58.5, 60.5, 62.5, 64.5].map(|x| zombie(&mut w, x));
    let kept = ["strata:name", "strata:owner", "strata:persistent"];
    let kept = kept.map(|name| {
        let mob = zombie(&mut w, 90.5);
        mark(&mut w, mob, name);
        mob
    });
    let cow = spawn(&mut w, "strata:cow", [80.5, 64.0, 8.5]);
    let there = |w: &World, mob: Entity| w.game.ecs.mobs.get(mob).is_some();
    wait(&mut w, 40);
    assert!(left.iter().any(|&mob| there(&w, mob)), "not at once");
    wait(&mut w, 20 * 400);
    assert!(there(&w, near) && there(&w, cow));
    assert!(kept.iter().all(|&mob| there(&w, mob)));
    assert!(!left.iter().any(|&mob| there(&w, mob)));

    // Past `beyond`, at once: the player went up.
    super::vitals_tests::place_body(&mut w, DVec3::new(8.5, 200.0, 8.5));
    w.game.set_mode(GameMode::Creative);
    wait(&mut w, 21);
    assert!(!there(&w, near));
    assert!(there(&w, cow) && kept.iter().all(|&mob| there(&w, mob)));
}

#[test]
fn by_day_monsters_leave_the_open_but_not_the_caves_nor_a_fight() {
    let mut w = land(|_| {});
    w.game.set_creature_limit(0);
    let stone = block(&w.content, "strata:stone");
    for (x, z) in (-60..=-20).flat_map(|x| (-20..=20).map(move |z| (x, z))) {
        w.loader.set_block(BlockPos::new(x, 68, z), stone);
    }
    let [cave, open, fight] = [-30.5, 40.5, 20.5]
        .map(|x| [0.0, 2.0, 4.0].map(|z| spawn(&mut w, "strata:zombie", [x, 64.0, z])));
    let left = |w: &World, all: [Entity; 3]| {
        all.iter()
            .filter(|&&mob| w.game.ecs.mobs.get(mob).is_some())
            .count()
    };
    wait(&mut w, 20 * 300);
    assert_eq!(
        [cave, open, fight].map(|all| left(&w, all)),
        [3; 3],
        "at night"
    );
    w.game.daylight = 1.0;
    wait(&mut w, 20 * 300);
    assert_eq!([cave, open, fight].map(|all| left(&w, all)), [3, 0, 3]);
}

#[test]
fn a_column_that_goes_takes_only_those_who_stay() {
    let mut w = land(|_| {});
    w.game.set_creature_limit(0);
    let at = [40.5, 64.0, 8.5];
    spawn(&mut w, "strata:zombie", at);
    let named = spawn(&mut w, "strata:zombie", at);
    mark(&mut w, named, "strata:name");
    spawn(&mut w, "strata:cow", at);
    wait(&mut w, 1);
    let away = crate::loader::Viewer {
        x: 8000.0,
        z: 0.0,
        yaw: 0.0,
        view_distance: 2,
    };
    w.loader.update(&away);
    wait(&mut w, 1);
    assert_eq!(w.game.ecs.mobs.iter().count(), 0);
    let grass = block(&w.content, "strata:grass_block");
    w.loader.insert(flat(ColumnPos { x: 2, z: 0 }, grass));
    wait(&mut w, 1);
    assert_eq!(places(&w, "strata:cow").len(), 1);
    assert_eq!(places(&w, "strata:zombie").len(), 1, "the named one");
}

#[test]
fn nobody_vanishes_before_the_eyes_of_the_player() {
    let mut w = land(|_| {});
    w.game.set_creature_limit(0);
    // To the north, where the player looks: too bright, and far enough to be forgotten.
    let seen = spawn(&mut w, "strata:zombie", [8.5, 64.0, -30.5]);
    let left = spawn(&mut w, "strata:zombie", [8.5, 64.0, -50.5]);
    w.game.daylight = 1.0;
    w.game.set_look([0.0, 0.0]);
    let there = |w: &World| [seen, left].map(|mob| w.game.ecs.mobs.get(mob).is_some());
    wait(&mut w, 20 * 400);
    assert_eq!(there(&w), [true, true]);
    w.game.set_look([std::f32::consts::PI, 0.0]);
    wait(&mut w, 20 * 400);
    assert_eq!(there(&w), [false, false]);
}
