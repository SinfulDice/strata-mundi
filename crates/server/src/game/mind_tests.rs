//! What creatures perceive and decide when left to themselves.

#![allow(clippy::unwrap_used)]

use super::mob_tests::{body, field, field_with, fill, spawn};
use super::tests::{World, hold, mine, wait};
use super::vitals_tests::place_body;
use super::*;
use crate::ecs::{Aim, Known, Thoughts, Travel};
use std::sync::Arc;
use strata_core::content::Content;
use strata_core::mind::{Behavior, Brick, Mind, Noise};
use strata_protocol::NetEntity;

const FAR: DVec3 = DVec3::new(-14.5, 64.0, -14.5);

/// The field, its creatures thinking, the player on the ground at `player` in survival.
pub(super) fn minded(player: [f64; 3]) -> World {
    awaken(field(), player)
}

pub(super) fn awaken(mut w: World, player: [f64; 3]) -> World {
    w.game.thinking = true;
    w.game.set_mode(GameMode::Survival);
    place_body(&mut w, DVec3::from(player));
    w.game.arriving = false;
    w
}

/// Gives the species `name` a mind of `behaviors`, the zombie's otherwise.
pub(super) fn give_mind(content: &mut Content, name: &str, behaviors: &[&str]) {
    let zombie = "strata:zombie".parse().unwrap();
    let mind = content
        .entities
        .by_identifier(&zombie)
        .unwrap()
        .mind
        .clone();
    let behaviors = (behaviors.iter().enumerate())
        .map(|(index, text)| {
            let mut behavior = ron::from_str::<Behavior>(text).unwrap();
            if let Brick::Eat { blocks, menu, .. } = &mut behavior.does {
                let key = |id| content.blocks.key(id).unwrap();
                *menu = blocks.iter().map(|(a, b)| (key(a), key(b))).collect();
            }
            (index.to_string(), behavior)
        })
        .collect();
    let mind = Mind {
        behaviors,
        ..(*mind.unwrap()).clone()
    };
    let name = name.parse().unwrap();
    for (_, id, entity) in content.entities.iter_mut() {
        if *id == name {
            entity.mind = Some(Arc::new(mind.clone()));
        }
    }
}

pub(super) fn thoughts(w: &World, mob: Entity) -> &Thoughts {
    w.game.ecs.thoughts.get(mob).unwrap()
}

fn knows(w: &World, mob: Entity) -> Option<Known> {
    thoughts(w, mob).of(w.game.player).copied()
}

/// The name of what its legs are doing.
pub(super) fn doing(w: &World, mob: Entity) -> String {
    let kind = w.game.ecs.mobs.get(mob).unwrap().kind;
    let mind = w.game.rules.entity(kind).unwrap().mind.as_ref().unwrap();
    let doing = thoughts(w, mob).moves.as_ref();
    doing.map_or_else(String::new, |doing| mind.behaviors[doing.index].0.clone())
}

/// Whether a zombie in the middle, looking north, sees at once the player `ahead` blocks
/// before it (behind if negative), once `edit` has put things in between.
fn seen(ahead: f64, edit: impl Fn(&mut World)) -> bool {
    let mut w = minded([8.5, 64.0, 8.5 - ahead]);
    edit(&mut w);
    let zombie = spawn(&mut w, "strata:zombie", [8.5, 64.0, 8.5]);
    wait(&mut w, 4);
    knows(&w, zombie).is_some_and(|known| known.visible)
}

#[test]
fn it_sees_ahead_and_not_through_what_hides() {
    let wall = |name: &'static str| move |w: &mut World| fill(w, [4, 64, 5], [12, 68, 5], name);
    assert!(seen(6.0, |_| {}));
    assert!(!seen(-6.0, |_| {}), "behind it");
    assert!(!seen(6.0, wall("strata:stone")));
    assert!(!seen(6.0, wall("strata:white_glass")), "tinted");
    assert!(!seen(6.0, wall("strata:oak_leaves")));
    assert!(seen(6.0, wall("strata:glass")));
    // A wall as high as its chest hides the feet, not the head.
    assert!(seen(6.0, |w| fill(
        w,
        [4, 64, 5],
        [12, 64, 5],
        "strata:stone"
    )));
}

#[test]
fn darkness_and_crouching_hide_and_a_torch_betrays() {
    let night = |w: &mut World| w.game.daylight = 0.0;
    let crouched = |w: &mut World| {
        let player = w.game.player;
        w.game.ecs.controls.get_mut(player).unwrap().sneaking = true;
    };
    assert!(seen(20.0, |_| {}));
    assert!(!seen(20.0, night), "too dark that far");
    assert!(seen(14.0, night));
    assert!(!seen(14.0, |w| {
        night(w);
        crouched(w);
    }));
    assert!(!seen(16.0, crouched));
    assert!(seen(12.0, crouched));
    assert!(seen(20.0, |w| {
        night(w);
        let torch = w.content.items.key(&"strata:torch".parse().unwrap());
        hold(w, torch);
    }));
}

#[test]
fn a_spectator_is_not_there_and_a_creative_player_is_left_in_peace() {
    for (mode, there) in [(GameMode::Spectator, false), (GameMode::Creative, true)] {
        let mut w = minded([8.5, 64.0, 5.5]);
        w.game.set_mode(mode);
        let zombie = spawn(&mut w, "strata:zombie", [8.5, 64.0, 8.5]);
        wait(&mut w, 60);
        assert_eq!(knows(&w, zombie).is_some(), there, "{mode:?}");
        assert_ne!(doing(&w, zombie), "hunt");
        assert!(thoughts(&w, zombie).acts.is_none());
    }
}

#[test]
fn without_monsters_only_who_strikes_first_is_attacked() {
    let mut w = minded([8.5, 64.0, 5.5]);
    w.game.set_monsters(false);
    let zombie = spawn(&mut w, "strata:zombie", [8.5, 64.0, 8.5]);
    wait(&mut w, 40);
    assert_ne!(doing(&w, zombie), "hunt");
    w.game.offend(zombie, w.game.player);
    wait(&mut w, 4);
    assert_eq!(doing(&w, zombie), "hunt");
}

#[test]
fn it_hears_through_walls_what_is_loud_enough() {
    let heard = |away: f64, noise: Noise| {
        let mut w = minded([8.5, 64.0, 8.5 + away]);
        let zombie = spawn(&mut w, "strata:zombie", [8.5, 64.0, 8.5]);
        fill(&mut w, [0, 64, 10], [16, 70, 10], "strata:stone");
        wait(&mut w, 6);
        assert_eq!(knows(&w, zombie), None);
        let at = w.game.player_body().unwrap().position;
        w.game.make_noise(noise, at, w.game.player);
        wait(&mut w, 2);
        let known = knows(&w, zombie);
        assert!(known.is_none_or(|known| !known.visible && known.at == at));
        known.is_some()
    };
    assert!(heard(6.0, Noise::Step) && !heard(9.0, Noise::Step));
    assert!(heard(12.0, Noise::Run) && !heard(3.0, Noise::Crouch));
}

#[test]
fn what_the_player_does_makes_noise() {
    let mut w = minded([8.5, 64.0, 8.5]);
    wait(&mut w, 20);
    let noises = |w: &World| -> Vec<Noise> { w.game.noises.since(0).map(|n| n.noise).collect() };
    assert_eq!(noises(&w), []);
    mine(&mut w, BlockPos::new(9, 63, 8));
    assert_eq!(noises(&w), [Noise::Break]);
    wait(&mut w, 20);
    assert_eq!(noises(&w), [], "it fades");
    let steps = |w: &mut World, sneaking: bool| {
        let player = w.game.player;
        w.game.ecs.controls.get_mut(player).unwrap().sneaking = sneaking;
        let before = w.game.player_body().unwrap().position - DVec3::X * 0.2;
        w.game.player_noises(Some(before));
    };
    steps(&mut w, false);
    steps(&mut w, true);
    assert_eq!(noises(&w), [Noise::Step, Noise::Crouch]);
    w.game.set_mode(GameMode::Creative);
    wait(&mut w, 20);
    steps(&mut w, false);
    assert_eq!(noises(&w), []);
}

#[test]
fn it_goes_where_it_lost_the_player_searches_then_forgets() {
    let mut w = minded([8.5, 64.0, 2.5]);
    let zombie = spawn(&mut w, "strata:zombie", [8.5, 64.0, 10.5]);
    wait(&mut w, 6);
    assert_eq!(doing(&w, zombie), "hunt");
    place_body(&mut w, FAR);
    wait(&mut w, 10);
    let known = knows(&w, zombie).unwrap();
    assert!(!known.visible && known.at.distance(DVec3::new(8.5, 64.0, 2.5)) < 0.5);
    let mut nearest = f64::INFINITY;
    for _ in 0..100 {
        wait(&mut w, 1);
        nearest = nearest.min(body(&w, zombie).position.distance(known.at));
    }
    assert!(nearest < 1.5, "it went to look: {nearest}");
    wait(&mut w, 120);
    assert_eq!(knows(&w, zombie), None);
    assert_ne!(doing(&w, zombie), "hunt");
}

#[test]
fn a_struck_cow_runs_away_then_calms_down() {
    let mut w = minded([8.5, 64.0, 8.5]);
    let cow = spawn(&mut w, "strata:cow", [8.5, 64.0, 6.8]);
    wait(&mut w, 20);
    assert_ne!(doing(&w, cow), "flee", "it does not mind the player");
    let id = NetEntity(cow.to_bits());
    assert!(w.game.attack_entity(&w.loader, id));
    let away = |w: &World| {
        let player = w.game.player_body().unwrap().position;
        body(w, cow).position.distance(player)
    };
    wait(&mut w, 4);
    assert_eq!(doing(&w, cow), "flee");
    wait(&mut w, 60);
    assert!(away(&w) > 9.0, "{}", away(&w));
    wait(&mut w, 100);
    assert_ne!(doing(&w, cow), "flee");
}

#[test]
fn a_herd_resents_the_blow_one_of_them_took() {
    let mut w = field_with(|content| {
        let flee = "(does: Flee(whom: [Offender], distance: 14), weight: 80)";
        give_mind(content, "strata:cow", &[flee]);
        let cow = "strata:cow".parse().unwrap();
        let kind = content.entities.key(&cow).unwrap();
        for (id, _, entity) in content.entities.iter_mut().filter(|(id, _, _)| *id == kind) {
            let mind = Arc::make_mut(entity.mind.as_mut().unwrap());
            mind.rally = 8.0;
            mind.others = std::iter::once((
                id,
                strata_core::mind::Bonds {
                    kin: true,
                    ..Default::default()
                },
            ))
            .collect();
        }
    });
    w = awaken(w, [8.5, 64.0, 12.5]);
    let [struck, near, far] = [[8.5, 64.0, 8.5], [12.5, 64.0, 8.5], [-8.5, 64.0, 8.5]]
        .map(|at| spawn(&mut w, "strata:cow", at));
    w.game.offend(struck, w.game.player);
    wait(&mut w, 4);
    let flees = |mob| thoughts(&w, mob).moves.is_some();
    assert!(flees(struck) && flees(near) && !flees(far));
}

#[test]
fn it_leaves_the_fire_and_goes_to_water_when_it_burns() {
    let mut w = minded([-12.5, 64.0, -12.5]);
    fill(&mut w, [6, 63, 8], [6, 63, 8], "strata:lava");
    fill(&mut w, [10, 63, 6], [12, 63, 10], "strata:water");
    let zombie = spawn(&mut w, "strata:zombie", [6.5, 63.5, 8.5]);
    w.game.ecs.healths.get_mut(zombie).unwrap().current = 1000.0;
    wait(&mut w, 100);
    let health = w.game.ecs.healths.get(zombie).unwrap();
    assert_eq!(w.game.ecs.mobs.get(zombie).unwrap().peril, None);
    let before = health.current;
    wait(&mut w, 60);
    assert!(w.game.ecs.healths.get(zombie).unwrap().current >= before);
}

#[test]
fn strolling_it_keeps_near_its_home_and_out_of_harm() {
    let mut w = minded([-12.5, 90.0, -12.5]);
    fill(&mut w, [0, 62, 12], [16, 63, 14], "strata:lava");
    fill(&mut w, [12, 55, -4], [14, 63, 10], "strata:air");
    fill(&mut w, [-4, 60, 4], [-2, 63, 10], "strata:water");
    w.game.set_mode(GameMode::Spectator);
    let home = DVec3::new(5.5, 64.0, 5.5);
    let cow = spawn(&mut w, "strata:cow", home.to_array());
    let (mut farthest, mut walked, mut turns) = (0.0_f64, 0.0, 0);
    let mut last = (body(&w, cow).position, doing(&w, cow));
    for _ in 0..4000 {
        wait(&mut w, 1);
        let now = (body(&w, cow).position, doing(&w, cow));
        walked += now.0.distance(last.0);
        turns += u32::from(now.1 != last.1);
        farthest = farthest.max(now.0.distance(home));
        assert!(now.0.y > 63.0, "it fell: {}", now.0);
        last = now;
    }
    let health = w.game.ecs.healths.get(cow).unwrap();
    assert_eq!(health.current, health.max);
    assert!(farthest < 24.0 && walked > 20.0, "{farthest} {walked}");
    assert!((4..120).contains(&turns), "{turns} changes of mind");
}

#[test]
fn between_two_wishes_it_does_not_dither() {
    // The player walks back and forth across the distance it follows from.
    let mut w = field_with(|content| {
        give_mind(
            content,
            "strata:cow",
            &[
                "(does: Follow(whom: [Player], near: 3, far: 6), weight: 30)",
                "(does: Rest(lasts: (60, 60)), weight: 10)",
            ],
        );
    });
    w = awaken(w, [8.5, 64.0, 14.4]);
    let cow = spawn(&mut w, "strata:cow", [8.5, 64.0, 8.5]);
    w.game.ecs.mobs.get_mut(cow).unwrap().yaw = std::f32::consts::PI;
    let (mut turns, mut last) = (0, doing(&w, cow));
    for tick in 0..400 {
        let away = if tick % 10 < 5 { 5.9 } else { 6.1 };
        let feet = body(&w, cow).position;
        place_body(&mut w, feet + DVec3::Z * away);
        wait(&mut w, 1);
        let now = doing(&w, cow);
        turns += u32::from(now != last);
        last = now;
    }
    assert!(turns <= 4, "{turns}");
}

#[test]
fn sent_by_hand_it_obeys_until_let_go() {
    let mut w = minded([8.5, 64.0, 5.5]);
    let zombie = spawn(&mut w, "strata:zombie", [8.5, 64.0, 8.5]);
    w.game.order_mob(zombie, true);
    let aim = Aim::Place {
        at: DVec3::new(20.5, 64.0, 20.5),
        within: 1.0,
    };
    w.game.mob_go(zombie, aim, false);
    wait(&mut w, 300);
    assert_eq!(w.game.mob_travel(zombie), Travel::Arrived);
    w.game.order_mob(zombie, false);
    wait(&mut w, 4);
    assert_ne!(doing(&w, zombie), "");
}

#[test]
fn the_same_world_lives_the_same_twice_and_looks_are_counted() {
    let run = || {
        let mut w = minded([8.5, 64.0, 8.5]);
        for (x, z) in (0..10).flat_map(|x| (0..10).map(move |z| (x, z))) {
            let name = ["strata:cow", "strata:zombie"][(x + z) % 2];
            let at = [x as f64 * 3.0 - 10.0, 64.0, z as f64 * 3.0 - 10.0];
            spawn(&mut w, name, at);
        }
        wait(&mut w, 20);
        let informed = (w.game.ecs.thoughts.iter()).filter(|(_, t)| !t.known.is_empty());
        let informed = informed.count();
        wait(&mut w, 180);
        let places: Vec<_> = (w.game.ecs.bodies.iter())
            .map(|(entity, body)| (entity, body.position.to_array(), body.velocity.to_array()))
            .collect();
        (places, informed)
    };
    let (first, second) = (run(), run());
    assert!(first == second, "it went otherwise");
    assert!(first.1 > 20, "{} know of the player", first.1);
}

#[test]
fn when_too_many_look_at_once_each_has_its_turn() {
    let mut w = minded([8.5, 64.0, -10.5]);
    let zombies: Vec<Entity> = (0..200)
        .map(|index| {
            let (x, z) = (f64::from(index % 20), f64::from(index / 20));
            spawn(&mut w, "strata:zombie", [x * 0.8, 64.0, z * 0.4])
        })
        .collect();
    let informed = |w: &World| {
        let sees = |&&mob: &&Entity| knows(w, mob).is_some_and(|known| known.visible);
        zombies.iter().filter(sees).count()
    };
    let mut before = 0;
    for _ in 0..16 {
        wait(&mut w, 1);
        let now = informed(&w);
        assert!(now <= before + 48, "{now} after {before}");
        before = now;
    }
    assert_eq!(before, zombies.len());
}
