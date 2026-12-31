//! What each species of companion brings, with its own mind and values.

use super::order_tests::{camp, health};
use crate::ecs::Entity;
use crate::game::mind_tests::{doing, minded};
use crate::game::mob_tests::{body, spawn};
use crate::game::mobs::raise_tests::{dropped, give, item, tend};
use crate::game::tests::{World, wait};
use crate::game::vitals_tests::place_body;
use glam::DVec3;
use strata_core::inventory::ItemStack;

/// One of this species with an owner, beside them.
fn tamed(w: &mut World, name: &str, at: [f64; 3]) -> Entity {
    let one = spawn(w, name, at);
    w.game.give_owner(one);
    one
}

/// How many meals of `food` it takes, one `hand` after another.
fn meals(w: &mut World, name: &str, food: &str) -> u32 {
    w.game.thinking = false;
    let one = spawn(w, name, [8.5, 64.0, 7.2]);
    give(w, food, 10);
    let mut meals = 0;
    while !w.game.is_tame(one) && meals < 10 {
        assert!(tend(w, one), "{name} refuses {food}");
        meals += 1;
    }
    w.game.remove_mob(one);
    w.game.thinking = true;
    meals
}

#[test]
fn a_wild_cat_comes_to_a_fish_and_to_nobody_else() {
    let mut w = minded([8.5, 64.0, 8.5]);
    let cat = spawn(&mut w, "strata:wildcat", [8.5, 64.0, 5.0]);
    wait(&mut w, 60);
    let away = |w: &World| (body(w, cat).position - body(w, w.game.player).position).length();
    assert!(away(&w) > 5.5, "{}", away(&w));
    give(&mut w, "strata:trout", 5);
    wait(&mut w, 160);
    assert!(away(&w) < 4.0, "{} {}", away(&w), doing(&w, cat));
    w.game.remove_mob(cat);
    let taken = [0; 6].map(|_| meals(&mut w, "strata:wildcat", "strata:sardine"));
    assert!(
        taken.iter().all(|meals| (2..=4).contains(meals)),
        "{taken:?}"
    );
}

#[test]
fn a_cat_leaps_on_who_its_owner_fights() {
    let mut w = camp();
    let cat = tamed(&mut w, "strata:wildcat", [8.5, 64.0, 6.5]);
    let zombie = spawn(&mut w, "strata:zombie", [8.5, 64.0, 0.5]);
    w.game.order_mob(zombie, true);
    let player = w.game.player;
    w.game.offend(zombie, player);
    let (mut top, mut first) = (0.0_f64, None);
    for _ in 0..200 {
        wait(&mut w, 1);
        let left = health(&w, zombie);
        if left < 20.0 && first.is_none() {
            first = Some(left);
        }
        if first.is_none() {
            top = top.max(body(&w, cat).position.y - 64.0);
        }
    }
    assert_eq!(first, Some(15.0), "the leap strikes first");
    assert!(top > 0.2, "{top}");
    assert!(health(&w, zombie) < 10.0, "then it claws");
}

#[test]
fn a_rabbit_notices_a_wild_cat_from_nearer_than_a_wolf() {
    let farthest = |hunter: &str| {
        (2..14).rev().find(|&away| {
            let mut w = minded([-14.5, 64.0, -14.5]);
            let rabbit = spawn(&mut w, "strata:rabbit", [8.5, 64.0, 16.5]);
            let one = spawn(&mut w, hunter, [8.5, 64.0, 16.5 - f64::from(away)]);
            w.game.order_mob(one, true);
            wait(&mut w, 8);
            doing(&w, rabbit) == "flee"
        })
    };
    let (cat, wolf) = (farthest("strata:wildcat"), farthest("strata:wolf"));
    assert!(cat.unwrap() + 3 <= wolf.unwrap(), "{cat:?} {wolf:?}");
}

#[test]
fn a_parrot_is_won_with_fruit() {
    let mut w = minded([8.5, 64.0, 8.5]);
    let taken = [0; 6].map(|_| meals(&mut w, "strata:parrot", "strata:apple"));
    assert!(
        taken.iter().all(|meals| (2..=5).contains(meals)),
        "{taken:?}"
    );
}

#[test]
fn a_parrot_follows_on_the_wing_and_comes_down_to_rest() {
    let mut w = minded([8.5, 64.0, 8.5]);
    let parrot = tamed(&mut w, "strata:parrot", [8.5, 66.0, -6.5]);
    wait(&mut w, 120);
    let away = (body(&w, parrot).position - body(&w, w.game.player).position).length();
    assert!(away < 6.0, "{away}");
    let landed = (0..600).any(|_| {
        wait(&mut w, 1);
        let body = body(&w, parrot);
        body.on_ground && !body.flying
    });
    assert!(
        landed,
        "{:?} {}",
        body(&w, parrot).position,
        doing(&w, parrot)
    );
    let above = tamed(&mut w, "strata:parrot", [6.5, 70.0, 8.5]);
    w.game.ecs.mobs.get_mut(above).unwrap().rearing.order = strata_core::companion::Order::Stay;
    wait(&mut w, 120);
    assert!(body(&w, above).position.y < 64.1, "told to stay, it lands");
}

#[test]
fn a_parrot_sings_its_owner_and_their_other_companions_better() {
    let mut w = camp();
    let parrot = tamed(&mut w, "strata:parrot", [8.5, 64.0, 6.5]);
    let dog = tamed(&mut w, "strata:dog", [10.5, 64.0, 7.5]);
    let stray = spawn(&mut w, "strata:cow", [6.5, 64.0, 7.5]);
    let player = w.game.player;
    for one in [player, dog, stray] {
        w.game.ecs.healths.get_mut(one).unwrap().current = 4.0;
    }
    wait(&mut w, 300);
    assert!(health(&w, player) >= 8.0, "{}", health(&w, player));
    assert!(health(&w, dog) >= 8.0, "{}", health(&w, dog));
    assert!(health(&w, stray) <= 5.0, "{}", health(&w, stray));
    assert!(w.game.is_tame(parrot));
}

#[test]
fn a_giant_tortoise_is_won_with_many_plants() {
    let mut w = minded([8.5, 64.0, 8.5]);
    let taken = [0; 6].map(|_| meals(&mut w, "strata:giant_tortoise", "strata:tall_grass"));
    assert!(
        taken.iter().all(|meals| (4..=8).contains(meals)),
        "{taken:?}"
    );
}

#[test]
fn a_giant_tortoise_draws_the_blows_meant_for_its_owner() {
    let mut w = camp();
    let tortoise = tamed(&mut w, "strata:giant_tortoise", [8.5, 64.0, 6.0]);
    let zombie = spawn(&mut w, "strata:zombie", [8.5, 64.0, 12.5]);
    w.game.settled_from = 0;
    let player = w.game.player;
    w.game.offend(zombie, player);
    wait(&mut w, 240);
    assert!(health(&w, player) >= 17.0, "{}", health(&w, player));
    let left = health(&w, tortoise);
    assert!((20.0..60.0).contains(&left), "{left}");
}

#[test]
fn a_giant_tortoise_follows_and_is_not_left_behind() {
    let mut w = camp();
    let tortoise = tamed(&mut w, "strata:giant_tortoise", [8.5, 64.0, 7.0]);
    let apart = |w: &World| {
        let mut mobs = w.game.ecs.mobs.iter().filter(|(_, mob)| mob.rearing.tame);
        let one = mobs.next().map(|(entity, _)| entity)?;
        assert!(mobs.next().is_none(), "never twice");
        Some((body(w, one).position - body(w, w.game.player).position).length())
    };
    let stand = |w: &mut World, z: f64| {
        place_body(w, DVec3::new(8.5, 64.0, z));
        w.game.ecs.bodies.get_mut(w.game.player).unwrap().on_ground = true;
    };
    stand(&mut w, 16.5);
    wait(&mut w, 100);
    assert!(apart(&w).unwrap() < 6.0, "it walks: {:?}", apart(&w));
    assert!(w.game.ecs.bodies.get(tortoise).is_some());
    // Its owner runs on, for longer than it can keep up.
    for step in 0..60 {
        stand(&mut w, 16.5 - f64::from(step) * 0.5);
        wait(&mut w, 2);
    }
    assert!(apart(&w).is_none_or(|away| away > 10.0));
    wait(&mut w, 400);
    assert!(apart(&w).is_some_and(|away| away < 8.0), "{:?}", apart(&w));
}

#[test]
fn a_ferret_brings_back_all_that_lies_around_and_loses_nothing() {
    let mut w = camp();
    tamed(&mut w, "strata:ferret", [8.5, 64.0, 6.5]);
    let all = [
        "strata:coal",
        "strata:stick",
        "strata:feather",
        "strata:dirt",
    ];
    let places = [
        [14.5, 64.0, 8.5],
        [3.5, 64.0, 3.5],
        [8.5, 64.0, 15.5],
        [2.5, 64.0, 12.5],
    ];
    for (name, at) in all.iter().zip(places) {
        let stack = ItemStack::new(item(&w, name), 5, &w.game.rules);
        w.game.spawn_drop(stack, DVec3::from(at), DVec3::ZERO);
    }
    let carried = |w: &World, name| w.game.inventory().slots.count(item(w, name));
    for _ in 0..900 {
        wait(&mut w, 1);
        for name in all {
            let there = carried(&w, name) + u32::from(dropped(&w, name));
            assert_eq!(there, 5, "{name}");
        }
    }
    assert_eq!(all.map(|name| carried(&w, name)), [5; 4]);
}

#[test]
fn a_ferret_is_won_with_eggs_and_leaves_fights_to_others() {
    let mut w = minded([8.5, 64.0, 8.5]);
    let taken = [0; 6].map(|_| meals(&mut w, "strata:ferret", "strata:egg"));
    assert!(
        taken.iter().all(|meals| (2..=4).contains(meals)),
        "{taken:?}"
    );
    let ferret = tamed(&mut w, "strata:ferret", [8.5, 64.0, 6.5]);
    let zombie = spawn(&mut w, "strata:zombie", [8.5, 64.0, 4.5]);
    w.game.order_mob(zombie, true);
    let player = w.game.player;
    w.game.offend(zombie, player);
    wait(&mut w, 80);
    let away = (body(&w, ferret).position - body(&w, zombie).position).length();
    assert!(away > 5.0, "{away}");
    assert_eq!(health(&w, zombie), 20.0);
}

#[test]
fn a_giant_firefly_comes_to_flowers_and_hovers_by_its_owner() {
    let mut w = minded([8.5, 64.0, 8.5]);
    let taken = [0; 6].map(|_| meals(&mut w, "strata:giant_firefly", "strata:daisy"));
    assert!(
        taken.iter().all(|meals| (2..=5).contains(meals)),
        "{taken:?}"
    );
    let firefly = tamed(&mut w, "strata:giant_firefly", [8.5, 65.0, -6.5]);
    wait(&mut w, 120);
    for _ in 0..20 {
        wait(&mut w, 10);
        let at = body(&w, firefly).position;
        let away = (at - body(&w, w.game.player).position).length();
        assert!(away < 11.0, "{away} {}", doing(&w, firefly));
    }
    assert!(body(&w, firefly).flying, "it rests in the air");
}
