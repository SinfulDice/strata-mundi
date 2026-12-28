//! Hens, rabbits, wolves hunting for themselves, and fish.

use super::raise_tests::{dropped, farm, ranch, rearing};
use crate::ecs::{Entity, MoveIntent};
use crate::game::mind_tests::doing;
use crate::game::mob_tests::{EAST, body, field, fill, spawn, state, want};
use crate::game::tests::{World, wait};

const PREY: [&str; 3] = ["strata:sheep", "strata:rabbit", "strata:chicken"];

fn count(w: &World, name: &str) -> usize {
    let kind = w.content.entities.key(&name.parse().unwrap()).unwrap();
    w.game
        .ecs
        .mobs
        .iter()
        .filter(|(_, mob)| mob.kind == kind)
        .count()
}

fn age(w: &mut World, mob: Entity, seconds: u32) {
    w.game.ecs.mobs.get_mut(mob).unwrap().age += seconds * 20;
}

fn hungry(w: &mut World, mob: Entity) {
    w.game.ecs.mobs.get_mut(mob).unwrap().sated_until = 0;
}

#[test]
fn a_hen_lays_from_time_to_time_and_a_chick_does_not() {
    let mut w = farm();
    let hen = spawn(&mut w, "strata:chicken", [2.5, 64.0, 14.5]);
    let chick = spawn(&mut w, "strata:chicken", [4.5, 64.0, 14.5]);
    w.game.make_young(chick);
    wait(&mut w, 25);
    let due = rearing(&w, hen).lays_at.unwrap() - state(&w, hen).age;
    assert!((280 * 20..=600 * 20).contains(&due), "{due}");
    assert_eq!(rearing(&w, chick).lays_at, None);
    assert_eq!(dropped(&w, "strata:egg"), 0, "not on arriving");
    for laid in 1..=3 {
        age(&mut w, hen, 600);
        age(&mut w, chick, 250);
        wait(&mut w, 45);
        assert_eq!(dropped(&w, "strata:egg"), laid);
    }
}

#[test]
fn a_falling_hen_comes_down_slowly_and_unhurt() {
    let mut w = farm();
    let hen = spawn(&mut w, "strata:chicken", [2.5, 80.0, 14.5]);
    let cow = spawn(&mut w, "strata:cow", [5.5, 69.0, 14.5]);
    wait(&mut w, 60);
    assert!(body(&w, cow).on_ground && !body(&w, hen).on_ground);
    let fall = body(&w, hen).velocity.y;
    assert!((-2.6..-1.0).contains(&fall), "{fall}");
    wait(&mut w, 120);
    assert!(body(&w, hen).on_ground);
    assert_eq!(w.game.ecs.healths.get(hen).unwrap().current, 4.0);
}

#[test]
fn a_rabbit_goes_by_hops_at_its_speed_and_climbs_a_block() {
    let mut w = farm();
    let rabbit = spawn(&mut w, "strata:rabbit", [-10.5, 64.0, 2.5]);
    want(&mut w, rabbit, MoveIntent { run: true, ..EAST });
    let (mut top, mut landed) = (0.0_f64, 0);
    for _ in 0..60 {
        wait(&mut w, 1);
        top = top.max(body(&w, rabbit).position.y - 64.0);
        landed += u32::from(body(&w, rabbit).on_ground);
    }
    assert!((0.25..0.45).contains(&top), "{top}");
    assert!((4..30).contains(&landed), "{landed}");
    let gone = body(&w, rabbit).position.x + 10.5;
    assert!((10.0..16.0).contains(&gone), "{gone}");
    fill(&mut w, [8, 64, 0], [20, 64, 6], "strata:stone");
    let step = MoveIntent { jump: true, ..EAST };
    want(&mut w, rabbit, step);
    wait(&mut w, 100);
    assert!(body(&w, rabbit).position.y >= 65.0);
}

/// Three wolves, hungry, and prey around.
fn wood() -> (World, [Entity; 3]) {
    let mut w = ranch(field());
    for index in 0..9 {
        let at = [
            f64::from(index % 3) * 4.0 + 14.5,
            64.0,
            f64::from(index / 3) * 4.0 + 14.5,
        ];
        spawn(&mut w, PREY[index as usize % 3], at);
    }
    let wolves = [2.5, 4.5, 6.5].map(|x| spawn(&mut w, "strata:wolf", [x, 64.0, 8.5]));
    wolves.iter().for_each(|&wolf| hungry(&mut w, wolf));
    (w, wolves)
}

fn left(w: &World) -> usize {
    PREY.iter().map(|name| count(w, name)).sum()
}

#[test]
fn a_hungry_pack_catches_one_animal_then_leaves_the_others_alone() {
    let (mut w, wolves) = wood();
    let mut waited = 0;
    while left(&w) == 9 && waited < 1200 {
        wait(&mut w, 1);
        waited += 1;
    }
    assert_eq!(left(&w), 8, "after {waited} ticks");
    for name in [
        "strata:mutton",
        "strata:rabbit",
        "strata:chicken",
        "strata:feather",
    ] {
        assert_eq!(dropped(&w, name), 0, "eaten whole");
    }
    for wolf in wolves {
        assert!(!w.game.is_hungry(wolf));
    }
    wait(&mut w, 3000);
    assert_eq!(left(&w), 8);
    wolves.iter().for_each(|&wolf| hungry(&mut w, wolf));
    let mut waited = 0;
    while left(&w) == 8 && waited < 6000 {
        wait(&mut w, 1);
        waited += 1;
    }
    assert_eq!(left(&w), 7, "one more, a day later");
}

#[test]
fn prey_runs_from_wolves_and_cows_do_not_mind() {
    let mut w = ranch(field());
    let sheep = spawn(&mut w, "strata:sheep", [8.5, 64.0, 8.5]);
    let cow = spawn(&mut w, "strata:cow", [6.5, 64.0, 8.5]);
    spawn(&mut w, "strata:wolf", [8.5, 64.0, 3.5]);
    let mut fled = false;
    for _ in 0..60 {
        wait(&mut w, 1);
        fled |= doing(&w, sheep) == "flee";
        assert_ne!(doing(&w, cow), "flee");
    }
    assert!(fled);
}

#[test]
fn a_struck_wolf_turns_on_the_player_with_its_pack_but_never_begins() {
    let mut w = ranch(field());
    crate::game::vitals_tests::place_body(&mut w, glam::DVec3::new(8.5, 64.0, 8.5));
    let wolves = [6.5, 10.5].map(|x| spawn(&mut w, "strata:wolf", [x, 64.0, 4.5]));
    let player = w.game.player;
    let health = |w: &World| w.game.ecs.healths.get(player).unwrap().current;
    let full = health(&w);
    wait(&mut w, 200);
    assert_eq!(health(&w), full);
    w.game.offend(wolves[0], player);
    wait(&mut w, 100);
    assert!(health(&w) < full);
    assert!(
        wolves
            .iter()
            .all(|&wolf| w.game.is_wronged_by(wolf, player))
    );
}

#[test]
fn a_shoal_keeps_together_in_the_water_and_a_fish_out_of_it_dies() {
    let mut w = ranch(field());
    fill(&mut w, [0, 56, 0], [15, 63, 15], "strata:water");
    let shoal = [[2.5, 2.5], [12.5, 2.5], [2.5, 12.5], [9.5, 9.5]]
        .map(|[x, z]| spawn(&mut w, "strata:sardine", [x, 60.0, z]));
    let stranded = spawn(&mut w, "strata:trout", [20.5, 64.0, 20.5]);
    wait(&mut w, 300);
    let middle = shoal
        .map(|fish| body(&w, fish).position)
        .iter()
        .sum::<glam::DVec3>()
        / 4.0;
    for fish in shoal {
        let at = body(&w, fish).position;
        assert!(at.distance(middle) < 6.0, "{at} from {middle}");
        assert!((55.9..64.0).contains(&at.y));
    }
    let mut waited = 300;
    while w.game.ecs.mobs.get(stranded).is_some() && waited < 1200 {
        wait(&mut w, 20);
        waited += 20;
    }
    assert!(w.game.ecs.mobs.get(stranded).is_none(), "{waited}");
    assert_eq!(count(&w, "strata:sardine"), 4);
}
