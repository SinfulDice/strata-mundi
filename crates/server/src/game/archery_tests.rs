use super::super::bag_tests::{contents, slot, stack, total};
use super::super::companions::species_tests::tamed;
use super::super::mob_tests::{fill, spawn};
use super::super::storage_tests::{item, put, survival};
use super::super::tests::{World, wait};
use super::super::*;
use glam::DVec3;
use strata_core::bag::BagContents;
use strata_core::physics::MoveInput;

const FULL: u32 = 22;

/// In survival at the middle of the ground, a bow in hand and `arrows` in the inventory,
/// looking south, level.
pub(in crate::game) fn archer(arrows: u16) -> World {
    let mut w = survival();
    fill(&mut w, [-16, 63, -16], [31, 63, 31], "strata:stone");
    fill(&mut w, [-16, 64, -16], [31, 80, 31], "strata:air");
    super::super::vitals_tests::place_body(&mut w, DVec3::new(8.5, 64.0, 2.5));
    put(&mut w, 0, "strata:bow", 1);
    if arrows > 0 {
        put(&mut w, 20, "strata:arrow", arrows);
    }
    w.game.set_look([std::f32::consts::PI, 0.0]);
    w.game.thinking = false;
    w
}

pub(in crate::game) fn draw(w: &mut World, ticks: u32) {
    let bow = item(w, "strata:bow");
    w.game.start_use(bow, 0);
    wait(w, ticks);
}

/// Draws for `ticks` and lets go; the damage of what flew off.
pub(in crate::game) fn shoot(w: &mut World, ticks: u32) -> Option<f32> {
    draw(w, ticks);
    w.game.release_use();
    let newest = w
        .game
        .ecs
        .projectiles
        .iter()
        .max_by_key(|(entity, _)| *entity);
    newest.map(|(_, flown)| flown.damage)
}

#[test]
fn the_longer_it_is_drawn_the_harder_it_hits() {
    let speed = |w: &World| {
        let flown = w.game.ecs.projectiles.iter().next();
        flown.map_or(0.0, |(_, flown)| flown.velocity.length())
    };
    let mut last = (0.0, 0.0);
    for ticks in [6, 12, FULL] {
        let mut w = archer(5);
        let damage = shoot(&mut w, ticks).unwrap();
        assert!(damage > last.0 && speed(&w) > last.1, "{ticks} ticks");
        last = (damage, speed(&w));
    }
    assert_eq!(last.0, 6.0);
    let mut w = archer(5);
    assert_eq!(shoot(&mut w, 200), Some(6.0), "no harder than fully drawn");
    let mut w = archer(5);
    assert_eq!(shoot(&mut w, 2), None, "hardly drawn");
    assert_eq!(total(&w, "strata:arrow"), 5);
}

#[test]
fn it_flies_where_the_player_looks() {
    let aims = [
        ([std::f32::consts::PI, 0.0], DVec3::Z),
        ([std::f32::consts::FRAC_PI_2, 0.0], DVec3::X),
        ([0.0, std::f32::consts::FRAC_PI_2], DVec3::Y),
    ];
    for (look, towards) in aims {
        let mut w = archer(1);
        w.game.set_look(look);
        shoot(&mut w, FULL).unwrap();
        let (_, flown) = w.game.ecs.projectiles.iter().next().unwrap();
        assert!(flown.velocity.normalize().dot(towards) > 0.999, "{look:?}");
    }
}

#[test]
fn it_costs_an_arrow_and_some_wear_and_nothing_without_arrows() {
    let mut w = archer(2);
    let new = slot(&w, 0).unwrap().durability;
    shoot(&mut w, FULL).unwrap();
    assert_eq!(slot(&w, 20).unwrap().count, 1);
    assert_eq!(slot(&w, 0).unwrap().durability, new.map(|uses| uses - 1));
    let mut w = archer(0);
    draw(&mut w, FULL);
    let control = w.game.ecs.controls.get(w.game.player).unwrap();
    assert!(control.using.is_none(), "nothing to draw it with");
    w.game.release_use();
    assert_eq!(w.game.ecs.projectiles.len(), 0);
}

#[test]
fn pouches_are_emptied_before_the_inventory() {
    let mut w = archer(3);
    let mut pouch = stack(&w, "strata:ammo_pouch", 1);
    let layout = w.game.rules.bags.get(pouch.item).unwrap().layout.clone();
    let mut inside = BagContents::read(&pouch.data, &layout).0;
    inside.storage.slots[4] = Some(stack(&w, "strata:arrow", 1));
    inside.write(&mut pouch.data);
    w.game
        .with_inventory(|inventory, _| inventory.slots.slots[12] = Some(pouch));
    shoot(&mut w, FULL).unwrap();
    assert_eq!(contents(&w, &slot(&w, 12).unwrap()).stacks().count(), 0);
    assert_eq!(slot(&w, 20).unwrap().count, 3);
    shoot(&mut w, FULL).unwrap();
    assert_eq!(slot(&w, 20).unwrap().count, 2);
}

#[test]
fn another_gesture_lowers_it_for_nothing() {
    let mut w = archer(4);
    draw(&mut w, FULL);
    w.game
        .lower_bow_for(strata_protocol::WorldAction::CancelUse);
    w.game.release_use();
    draw(&mut w, FULL);
    w.game.with_inventory(|inventory, _| inventory.selected = 3);
    wait(&mut w, 2);
    w.game.release_use();
    assert_eq!(w.game.ecs.projectiles.len(), 0);
    assert_eq!(total(&w, "strata:arrow"), 4);
}

#[test]
fn it_slows_who_draws_it() {
    let mut w = archer(1);
    let walked = |w: &mut World| {
        let from = w.game.player_body().unwrap().position;
        super::super::vitals_tests::walk(
            w,
            MoveInput {
                wish: [0.0, 1.0],
                ..MoveInput::default()
            },
            15,
        );
        w.game.player_body().unwrap().position.distance(from)
    };
    let free = walked(&mut w);
    let mut w = archer(1);
    draw(&mut w, 1);
    let drawn = walked(&mut w);
    assert!(drawn < free * 0.6 && drawn > 0.1, "{drawn} against {free}");
}

#[test]
fn what_is_thrown_goes_where_the_player_looks() {
    let mut w = archer(1);
    w.game.set_look([std::f32::consts::FRAC_PI_2, 0.5]);
    let arrow = stack(&w, "strata:arrow", 1);
    w.game.throw_all([arrow]);
    let (_, drop) = w.game.ecs.drops.iter().next().unwrap();
    assert!(drop.body.velocity.x > 0.1 && drop.body.velocity.y > 0.1);
}

#[test]
fn creative_shoots_for_free() {
    let mut w = archer(0);
    w.game.set_mode(GameMode::Creative);
    assert_eq!(shoot(&mut w, FULL), Some(6.0));
    let (_, flown) = w.game.ecs.projectiles.iter().next().unwrap();
    assert!(flown.item.is_none(), "nobody takes it back");
}

#[test]
fn it_wounds_creatures_but_not_the_companions_of_the_archer() {
    for tame in [false, true] {
        let mut w = archer(1);
        let at = [8.5, 64.0, 7.5];
        let wolf = match tame {
            true => tamed(&mut w, "strata:wolf", at),
            false => spawn(&mut w, "strata:wolf", at),
        };
        let behind = spawn(&mut w, "strata:cow", [8.5, 64.0, 10.5]);
        w.game.set_look([std::f32::consts::PI, -0.12]);
        shoot(&mut w, FULL).unwrap();
        wait(&mut w, 20);
        let hurt = |entity| {
            let health = w.game.ecs.healths.get(entity).unwrap();
            health.current < health.max
        };
        assert_eq!((hurt(wolf), hurt(behind)), (!tame, tame));
        assert_eq!(total(&w, "strata:arrow"), 0, "used up");
    }
}

#[test]
fn a_bow_hardly_drawn_hardly_pushes() {
    let pushed = |ticks: u32| {
        let mut w = archer(1);
        let cow = spawn(&mut w, "strata:cow", [8.5, 64.0, 5.5]);
        w.game.set_look([std::f32::consts::PI, -0.25]);
        shoot(&mut w, ticks).unwrap();
        wait(&mut w, 20);
        let at = w.game.ecs.bodies.get(cow).unwrap().position.z;
        assert!(at > 5.5, "hit");
        at - 5.5
    };
    let (little, full) = (pushed(9), pushed(FULL));
    assert!(little < full * 0.7, "{little} and {full}");
}
