//! Creatures among their own: herds and packs.

#![allow(clippy::unwrap_used)]

use super::mind_edge_tests::edit_mind;
use super::mind_tests::{awaken, doing, give_mind, minded, thoughts};
use super::mob_tests::{body, field_with, fill, spawn};
use super::tests::{World, wait};
use super::vitals_tests::place_body;
use super::*;
use strata_core::mind::Noise;

/// A hunter in a pack: no species of the game is one yet.
const PACK: [&str; 3] = [
    "(does: Flee(whom: [Offender, Enemies], distance: 20), weight: 80, when: [HealthBelow(0.3)])",
    "(does: Surround((whom: [Enemies], radius: 3, search: 4, call: 16)), weight: 60)",
    "(does: Rest(lasts: (60, 60)), weight: 10)",
];

pub(super) fn pack(player: [f64; 3]) -> World {
    let mut w = field_with(|content| {
        give_mind(content, "strata:cow", &PACK);
        let cow = content.entities.key(&"strata:cow".parse().unwrap());
        edit_mind(content, "strata:cow", |mind| {
            let kin = strata_core::mind::Bonds {
                kin: true,
                ..Default::default()
            };
            mind.others = std::iter::once((cow.unwrap(), kin)).collect();
        });
    });
    w = awaken(w, player);
    w
}

pub(super) fn place(w: &World, mob: Entity) -> DVec3 {
    body(w, mob).position
}

fn spread(w: &World, mobs: &[Entity]) -> f64 {
    let middle = mobs.iter().map(|&mob| place(w, mob)).sum::<DVec3>() / mobs.len() as f64;
    let away = mobs.iter().map(|&mob| place(w, mob).distance(middle));
    away.fold(0.0, f64::max)
}

#[test]
fn a_scattered_herd_comes_together_without_piling_up_or_dithering() {
    let mut w = minded([-12.5, 90.0, -12.5]);
    w.game.set_mode(GameMode::Spectator);
    let cows = [
        [0.5, 0.5],
        [16.5, 0.5],
        [0.5, 16.5],
        [16.5, 16.5],
        [8.5, 20.5],
        [22.5, 8.5],
    ]
    .map(|[x, z]| spawn(&mut w, "strata:cow", [x, 64.0, z]));
    assert!(spread(&w, &cows) > 10.0);
    wait(&mut w, 600);
    assert!(spread(&w, &cows) < 9.0, "{}", spread(&w, &cows));
    let (mut turns, mut last) = (0, cows.map(|cow| doing(&w, cow)));
    let (mut piled, mut far) = (0, 0);
    for _ in 0..1200 {
        wait(&mut w, 1);
        let now = cows.map(|cow| doing(&w, cow));
        turns += now.iter().zip(&last).filter(|(a, b)| a != b).count();
        last = now;
        far += u32::from(spread(&w, &cows) > 16.0);
        let close = |a: usize, b: usize| place(&w, cows[a]).distance(place(&w, cows[b])) < 0.6;
        piled += (0..6)
            .flat_map(|a| (0..a).map(move |b| (a, b)))
            .filter(|&(a, b)| close(a, b))
            .count();
    }
    assert!(turns < 6 * 50, "{turns} changes of mind in a minute");
    assert!(piled < 60, "{piled}");
    assert_eq!(far, 0, "it stays together");
}

#[test]
fn a_herd_flees_as_one_then_gathers() {
    let mut w = minded([8.5, 64.0, 9.5]);
    let cows = [[8.5, 8.0], [5.5, 5.5], [11.5, 5.5], [8.5, 3.5]]
        .map(|[x, z]| spawn(&mut w, "strata:cow", [x, 64.0, z]));
    wait(&mut w, 10);
    let id = strata_protocol::NetEntity(cows[0].to_bits());
    assert!(w.game.attack_entity(&w.loader, id));
    wait(&mut w, 4);
    for cow in cows {
        assert_eq!(doing(&w, cow), "flee");
    }
    wait(&mut w, 100);
    for cow in cows {
        assert!(place(&w, cow).distance(DVec3::new(8.5, 64.0, 9.5)) > 9.0);
    }
    wait(&mut w, 600);
    assert!(spread(&w, &cows) < 9.0, "{}", spread(&w, &cows));
    assert!(cows.iter().all(|&cow| doing(&w, cow) != "flee"));
}

#[test]
fn a_pack_closes_in_from_every_side() {
    let at = DVec3::new(8.5, 64.0, 4.5);
    let mut w = pack(at.to_array());
    let hunters = [6.5, 8.5, 10.5].map(|x| spawn(&mut w, "strata:cow", [x, 64.0, 16.5]));
    let mut reached = false;
    for _ in 0..400 {
        wait(&mut w, 1);
        place_body(&mut w, at);
        let mut angles = hunters.map(|mob| {
            let offset = place(&w, mob) - at;
            offset.z.atan2(offset.x)
        });
        angles.sort_by(f64::total_cmp);
        let turn = std::f64::consts::TAU;
        let gaps = [
            angles[1] - angles[0],
            angles[2] - angles[1],
            angles[0] + turn - angles[2],
        ];
        let near = hunters.iter().all(|&mob| place(&w, mob).distance(at) < 2.5);
        reached |= near && gaps.iter().all(|&gap| gap < 3.3);
    }
    assert!(reached, "they queued on one side");
}

#[test]
fn one_who_sees_the_quarry_tells_the_others() {
    let mut w = pack([8.5, 64.0, 4.5]);
    // Behind a wall, open for the first one only.
    fill(&mut w, [10, 64, 0], [10, 68, 14], "strata:stone");
    let seer = spawn(&mut w, "strata:cow", [8.5, 64.0, 12.5]);
    let blind = spawn(&mut w, "strata:cow", [13.5, 64.0, 10.5]);
    let far = spawn(&mut w, "strata:cow", [30.5, 64.0, 30.5]);
    w.game.ecs.mobs.get_mut(far).unwrap().yaw = std::f32::consts::PI;
    wait(&mut w, 30);
    let player = w.game.player;
    assert!(thoughts(&w, seer).of(player).is_some());
    assert_eq!(doing(&w, blind), "1", "it hunts too");
    assert!(thoughts(&w, far).of(player).is_none(), "too far to be told");
}

#[test]
fn hurt_it_leaves_the_hunt() {
    let mut w = pack([8.5, 64.0, 4.5]);
    let hunter = spawn(&mut w, "strata:cow", [8.5, 64.0, 10.5]);
    wait(&mut w, 10);
    assert_eq!(doing(&w, hunter), "1");
    w.game.ecs.healths.get_mut(hunter).unwrap().current = 2.0;
    wait(&mut w, 60);
    let player = w.game.player_body().unwrap().position;
    assert!(place(&w, hunter).distance(player) > 8.0);
}

#[test]
fn creatures_hear_those_that_matter_to_them_and_cost_nothing_otherwise() {
    for listens in [false, true] {
        let mut w = field_with(|content| {
            let zombie = content.entities.key(&"strata:zombie".parse().unwrap());
            let hunt = "(does: Hunt(whom: [Prey], search: 3), weight: 5)";
            give_mind(content, "strata:cow", &[hunt][..usize::from(listens)]);
            edit_mind(content, "strata:cow", |mind| {
                let prey = strata_core::mind::Bonds {
                    prey: true,
                    ..Default::default()
                };
                mind.others.insert(zombie.unwrap(), prey);
            });
        });
        w = awaken(w, [-12.5, 64.0, -12.5]);
        let zombie = spawn(&mut w, "strata:zombie", [8.5, 64.0, 13.5]);
        let cow = spawn(&mut w, "strata:cow", [8.5, 64.0, 8.5]);
        let place = DVec3::new(14.5, 64.0, 13.5);
        w.game.order_mob(zombie, true);
        let aim = crate::ecs::Aim::Place {
            at: place,
            within: 1.0,
        };
        w.game.mob_go(zombie, aim, true);
        wait(&mut w, 12);
        let heard = w
            .game
            .noises
            .since(0)
            .any(|noise| noise.noise == Noise::Run);
        assert_eq!(heard, listens);
        assert_eq!(thoughts(&w, cow).of(zombie).is_some(), listens);
    }
}
