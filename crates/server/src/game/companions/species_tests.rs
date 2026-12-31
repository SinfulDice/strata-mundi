//! What each species of companion brings, with its own mind and values.

use super::order_tests::{camp, health};
use crate::ecs::Entity;
use crate::game::mind_tests::{doing, minded};
use crate::game::mob_tests::{body, spawn};
use crate::game::mobs::raise_tests::{give, tend};
use crate::game::tests::{World, wait};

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
