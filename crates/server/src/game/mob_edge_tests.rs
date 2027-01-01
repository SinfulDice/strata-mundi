//! Creatures where things go wrong: no room, no ground yet, wild saves, simultaneous harm.

#![allow(clippy::unwrap_used)]

use super::combat_tests::strike;
use super::mob_life_tests::{about, arena, health};
use super::mob_tests::{EAST, body, field, fill, spawn, state, want};
use super::tests::wait;
use super::vitals_tests::place_body;
use super::*;
use crate::ecs::MoveIntent;
use strata_core::chunk::Column;
use strata_core::coords::ColumnPos;
use strata_core::survival::EffectGrant;

const HOME: ColumnPos = ColumnPos { x: 0, z: 0 };

#[test]
fn a_young_one_grows_away_from_the_corner_or_waits_for_room() {
    let mut w = field();
    // A room whose walls are one block thick.
    fill(&mut w, [3, 64, 3], [8, 66, 8], "strata:stone");
    fill(&mut w, [4, 64, 4], [7, 66, 7], "strata:air");
    let calf = spawn(&mut w, "strata:cow", [4.23, 64.0, 4.23]);
    w.game.resize_mob(calf, 0.5);
    wait(&mut w, 1);
    w.game.resize_mob(calf, 1.0);
    wait(&mut w, 10);
    let grown = body(&w, calf);
    assert_eq!(state(&w, calf).scale, 1.0);
    assert!(grown.aabb().min.x >= 4.0 && grown.aabb().min.z >= 4.0);
    assert!(grown.position.distance(DVec3::new(4.45, 64.0, 4.45)) < 0.01);

    // Under a ceiling one block high, until it is gone.
    fill(&mut w, [10, 64, 10], [12, 65, 12], "strata:stone");
    fill(&mut w, [11, 64, 11], [11, 64, 11], "strata:air");
    let held = spawn(&mut w, "strata:cow", [11.5, 64.0, 11.5]);
    w.game.resize_mob(held, 0.5);
    w.game.resize_mob(held, 1.0);
    wait(&mut w, 40);
    assert_eq!(state(&w, held).scale, 0.5);
    assert_eq!(health(&w, held), 10.0);
    fill(&mut w, [11, 65, 11], [11, 65, 11], "strata:air");
    wait(&mut w, 10);
    assert_eq!(state(&w, held).scale, 1.0);
}

#[test]
fn what_a_save_says_wild_is_brought_back_or_kept_aside() {
    let mut w = field();
    let cow = spawn(&mut w, "strata:cow", [2.5, 64.0, 2.5]);
    let (_, model) = w.game.saved_mobs().remove(0);
    w.game.ecs.despawn(cow);
    let mut put = |edit: &dyn Fn(&mut crate::save::SavedMob)| {
        let mut saved = model.clone();
        edit(&mut saved);
        w.loader.mobs.put(HOME, saved);
    };
    put(&|mob| mob.position[1] = 600.0);
    put(&|mob| mob.velocity = [1e200, -1e200, 0.0]);
    put(&|mob| mob.position[0] = f64::NAN);
    put(&|mob| (mob.age, mob.breathless) = (u32::MAX, u32::MAX));
    w.game.wake_column_mobs(&mut w.loader, HOME);
    let heights: Vec<f64> = (w.game.ecs.bodies.iter())
        .filter(|(entity, _)| w.game.ecs.mobs.get(*entity).is_some())
        .map(|(_, body)| body.position.y)
        .collect();
    assert_eq!(heights.len(), 3);
    assert!(heights.iter().any(|y| (500.0..512.0).contains(y)));
    wait(&mut w, 2);
    let waiting = w.loader.mobs.take(HOME, |_| true).len();
    assert_eq!(waiting, 1, "the lost one is kept");
}

#[test]
fn a_flyer_comes_back_flying() {
    let mut w = field();
    let bat = spawn(&mut w, "test:bat", [8.5, 64.0, 8.5]);
    let up = MoveIntent {
        rise: 1.0,
        ..MoveIntent::default()
    };
    want(&mut w, bat, up);
    wait(&mut w, 10);
    let (_, saved) = w.game.saved_mobs().remove(0);
    w.game.ecs.despawn(bat);
    w.loader.mobs.put(HOME, saved);
    w.game.wake_column_mobs(&mut w.loader, HOME);
    let (bat, _) = w.game.ecs.mobs.iter().next().unwrap();
    assert!(body(&w, bat).flying);
}

#[test]
fn a_blow_kills_at_once_even_asleep_and_healing_does_not_bring_back() {
    let mut w = arena();
    // The next column is not there: the cow does not live this tick.
    place_body(&mut w, DVec3::new(29.5, 64.0, 8.5));
    let cow = spawn(&mut w, "strata:cow", [31.7, 64.0, 8.5]);
    wait(&mut w, 1);
    assert!(!state(&w, cow).awake);
    w.game.ecs.healths.get_mut(cow).unwrap().current = 0.5;
    assert!(strike(&mut w, cow).is_some());
    assert!(w.game.ecs.mobs.get(cow).is_none(), "gone before any save");
    assert_ne!(w.game.ecs.orbs.len(), 0, "and credited");

    let healed = spawn(&mut w, "strata:cow", [8.5, 64.0, 8.5]);
    let heals = EffectGrant {
        effect: "strata:healing".parse().unwrap(),
        seconds: 60.0,
        strength: 1.0,
    };
    let effects = w.game.ecs.effects.get_mut(healed).unwrap();
    effects.give(&heals);
    for (from, revived) in [(0.0, false), (1.0, true)] {
        w.game.ecs.healths.get_mut(healed).unwrap().current = from;
        for _ in 0..200 {
            w.game.effects_tick(healed, false);
        }
        assert_eq!(health(&w, healed) > from, revived);
    }
}

#[test]
fn a_harmless_blow_earns_nothing() {
    let mut w = arena();
    let cow = spawn(&mut w, "strata:cow", [8.5, 64.0, 6.0]);
    wait(&mut w, 1);
    let calm = w.game.ecs.healths.get_mut(cow).unwrap();
    calm.hurt(9.0, false, 100);
    assert!(strike(&mut w, cow).is_some_and(|blow| blow.amount == 0.0));
    assert_eq!(state(&w, cow).struck, None);
}

#[test]
fn a_head_above_a_wall_can_be_struck() {
    let mut w = arena();
    fill(&mut w, [8, 64, 7], [8, 64, 7], "strata:stone");
    let zombie = spawn(&mut w, "strata:zombie", [8.5, 64.0, 6.4]);
    wait(&mut w, 1);
    assert!(strike(&mut w, zombie).is_some());
    fill(&mut w, [8, 65, 7], [8, 65, 7], "strata:stone");
    wait(&mut w, 20);
    assert!(strike(&mut w, zombie).is_none(), "hidden");
}

#[test]
fn a_look_gone_wrong_does_not_freeze_the_next_ones() {
    let mut w = arena();
    let cow = spawn(&mut w, "strata:cow", [2.5, 64.0, 8.5]);
    let id = cow.net();
    let look = |yaw| MoveIntent {
        look: Some([yaw, 0.0]),
        ..MoveIntent::default()
    };
    for yaw in [0.5, f32::NAN] {
        want(&mut w, cow, look(yaw));
        wait(&mut w, 2);
    }
    about(&mut w, id);
    want(&mut w, cow, look(0.8));
    wait(&mut w, 1);
    assert!(about(&mut w, id).contains(&ServerMessage::EntityLooked {
        id,
        yaw: 0.8,
        pitch: 0.0
    }));
}

#[test]
fn a_herd_pushes_the_player_no_more_than_one_creature() {
    let mut w = arena();
    for z in 0..6 {
        spawn(&mut w, "strata:cow", [9.0, 64.0, 8.3 + 0.05 * f64::from(z)]);
    }
    w.game.mobs_tick(&mut w.loader);
    let velocity = w.game.player_body().unwrap().velocity;
    let speed = velocity.with_y(0.0).length();
    assert!((0.1..=0.5 + 1e-9).contains(&speed), "{speed}");
}

#[test]
fn a_creature_is_told_after_its_ground() {
    let mut w = arena();
    let far = ColumnPos { x: 2, z: 0 };
    w.loader.insert(Column::empty(far));
    w.loader.forget_sent(far);
    let cow = spawn(&mut w, "strata:cow", [33.5, 64.0, 8.5]);
    place_body(&mut w, DVec3::new(20.5, 64.0, 8.5));
    want(&mut w, cow, EAST);
    wait(&mut w, 1);
    assert!(about(&mut w, cow.net()).is_empty());
    w.loader.insert(Column::empty(far));
    wait(&mut w, 1);
    assert!(!about(&mut w, cow.net()).is_empty());
}

#[test]
fn saved_in_the_middle_of_a_hunt_a_monster_comes_back_and_hunts_again() {
    for species in ["spider", "puffball", "cave_prowler", "giant_bat"] {
        let mut w = super::mind_tests::minded([8.5, 64.0, 2.5]);
        w.game.daylight = 0.0;
        let hunts = |w: &mut super::tests::World, mob| {
            (0..400).any(|tick| {
                if tick % 20 == 0 {
                    let (at, player) = (DVec3::new(8.5, 64.0, 2.5), w.game.player);
                    w.game.make_noise(strata_core::mind::Noise::Run, at, player);
                }
                w.game.ecs.healths.get_mut(w.game.player).unwrap().current = 20.0;
                wait(w, 1);
                let doing = super::mind_tests::doing(w, mob);
                ["hunt", "stalk", "swell", "swoop", "circle"].contains(&doing.as_str())
            })
        };
        let mob = spawn(&mut w, &format!("strata:{species}"), [8.5, 64.0, 9.5]);
        assert!(hunts(&mut w, mob), "{species}");
        w.game.ecs.healths.get_mut(mob).unwrap().current = 3.0;
        let at = body(&w, mob).position;
        let (_, saved) = w.game.saved_mob(mob).unwrap();
        w.game.remove_mob(mob);
        let back = w.game.wake_mob(&saved).unwrap();
        assert_eq!(health(&w, back), 3.0, "{species}");
        assert!(body(&w, back).position.distance(at) < 1e-6, "{species}");
        assert!(hunts(&mut w, back), "{species} again");
    }
}
