//! Monsters far from lights and buildings, and around them.

#![allow(clippy::unwrap_used)]

use super::spawn_tests::{SEED, land, places};
use super::tests::{World, block, wait};
use super::*;
use strata_core::content::Content;
use strata_core::dimension::DimensionId;
use strata_core::spawning::Refuge;

/// Half a second between two waves: enough to tell a rate.
fn wild(content: &mut Content) {
    for (_, category) in &mut content.spawning.categories {
        category.every = if category.monsters { 0.5 } else { 0.0 };
    }
}

/// `count` blocks of `name` on the ground, in rows beside the player.
fn build(w: &mut World, name: &str, count: i32) {
    let id = block(&w.content, name);
    for step in 0..count {
        let pos = BlockPos::new(4 + step % 10, 64 + step / 100, 10 + step / 10 % 10);
        w.loader.set_block(pos, id);
    }
    wait(w, 20);
}

/// Monsters after a while: as many as may be.
fn crowd(edit: &dyn Fn(&mut World)) -> usize {
    let mut w = land(wild);
    edit(&mut w);
    wait(&mut w, 2000);
    assert!(!w.game.is_dead());
    places(&w, "strata:zombie").len()
}

#[test]
fn monsters_are_many_in_the_wild_and_rare_around_a_home() {
    let far = crowd(&|_| {});
    let limit = {
        let w = land(|_| {});
        let monsters = &w.content.spawning.categories;
        let monsters = monsters.iter().find(|(_, category)| category.monsters);
        monsters.unwrap().1.limit as usize
    };
    assert_eq!(far, limit);
    let lit = crowd(&|w| build(w, "strata:lantern", 5));
    let furnished = crowd(&|w| build(w, "strata:chest", 9));
    for home in [lit, furnished] {
        assert!(home * 5 <= far, "{home} instead of {far}");
    }
    // Walls alone help a little, however many.
    let built = crowd(&|w| build(w, "strata:oak_planks", 400));
    assert!(built < far && built * 2 > far, "{built} instead of {far}");
    let torch = crowd(&|w| build(w, "strata:torch", 1));
    assert!(
        torch > usize::midpoint(far, lit),
        "one torch is no home: {torch}"
    );
    // What nature is made of is no building, however much was changed.
    assert_eq!(crowd(&|w| build(w, "strata:stone", 90)), far);
    assert_eq!(crowd(&|w| build(w, "strata:lava", 1)), far);
}

#[test]
fn a_home_far_away_or_pulled_down_calms_nothing() {
    let far = crowd(&|_| {});
    let away = crowd(&|w| {
        let lantern = block(&w.content, "strata:lantern");
        for x in 0..10 {
            w.loader
                .set_block(BlockPos::new(88 + x % 8, 64 + x / 8, 90), lantern);
        }
        wait(w, 20);
    });
    assert_eq!(away, far);
    let gone = crowd(&|w| {
        build(w, "strata:lantern", 5);
        assert!(w.game.calm_here() > 0.8);
        build(w, "strata:air", 5);
        assert_eq!(w.game.calm_here(), 0.0);
    });
    assert_eq!(gone, far);
}

#[test]
fn the_world_chooses_how_dangerous_the_wild_is() {
    let at = |danger, home| {
        crowd(&move |w| {
            w.game.set_wild_danger(danger);
            if home {
                build(w, "strata:lantern", 5);
            }
        })
    };
    let even = at(0, false);
    assert_eq!(even, at(0, true), "the same everywhere");
    assert!(even < at(100, false) && even > at(100, true));
    // Half as many again, and no more around a home.
    assert_eq!(at(200, false) * 2, at(100, false) * 3);
    assert!(at(200, true) <= at(100, true));
    let rate = |danger| {
        let mut w = land(|content| {
            wild(content);
            for (_, category) in &mut content.spawning.categories {
                category.limit = 1000;
            }
        });
        w.game.set_creature_limit(200);
        w.game.set_wild_danger(danger);
        wait(&mut w, 300);
        places(&w, "strata:zombie").len()
    };
    assert!(rate(200) > rate(100), "{} {}", rate(200), rate(100));
}

/// All those that came by themselves after a while, and the monsters among them, the
/// setting « Most creatures » at 40.
fn on_the_ds(danger: u16) -> (usize, usize) {
    let mut w = land(wild);
    w.game.set_creature_limit(40);
    w.game.set_wild_danger(danger);
    let mut all = 0;
    for _ in 0..40 {
        wait(&mut w, 50);
        all = all.max(w.game.ecs.mobs.iter().count());
    }
    (all, places(&w, "strata:zombie").len())
}

#[test]
fn a_more_dangerous_wild_stays_within_the_most_creatures_chosen() {
    let (_, usual) = on_the_ds(100);
    let (all, monsters) = on_the_ds(200);
    assert!(monsters > usual, "{monsters} instead of {usual}");
    assert!(all <= 40, "{all}");
}

/// The monsters in excess take from nobody more than their excess.
#[test]
fn animals_lose_no_more_than_the_monsters_in_excess_in_a_more_dangerous_wild() {
    let animals = |danger| {
        let mut w = land(|content| {
            wild(content);
            for (_, category) in &mut content.spawning.categories {
                category.settles = 0.0;
            }
        });
        w.game.set_creature_limit(40);
        w.game.set_wild_danger(danger);
        wait(&mut w, 2000);
        let categories = &w.game.rules.spawning.categories;
        let of = |wild: bool| {
            (0..categories.len()).find(|&index| {
                let (name, category) = &categories[index];
                category.monsters == wild && (wild || name.name() == "animals")
            })
        };
        let (animals, monsters) = (of(false).unwrap(), of(true).unwrap());
        (w.game.room_for(animals), w.game.count_of(monsters))
    };
    let ((calm, usual), (wild, more)) = (animals(100), animals(200));
    assert!(more > usual, "{more} instead of {usual}");
    assert!(wild + (more - usual) >= calm, "{wild} instead of {calm}");
    assert!(wild * 3 >= calm * 2, "{wild} instead of {calm}");
}

#[test]
fn groups_come_where_nobody_lives_rather_than_at_the_door() {
    let mut w = land(|content| {
        wild(content);
        let monsters = &mut content.spawning.categories;
        for (_, category) in monsters {
            category.limit = 1000;
            if let Some(wild) = &mut category.wild {
                wild.near = 0.0;
            }
        }
    });
    w.game.set_creature_limit(200);
    // The home is 40 blocks east of the player: rows of chests, which light nothing.
    let chest = block(&w.content, "strata:chest");
    for cell in 0..400 {
        let pos = BlockPos::new(48 + cell % 20, 60, cell / 20);
        w.loader.set_block(pos, chest);
    }
    wait(&mut w, 2000);
    // Around the home, and as far on the other side.
    let around = |x: f64| {
        let middle = DVec3::new(x, 64.0, 9.0);
        let all = places(&w, "strata:zombie");
        all.iter().filter(|at| at.distance(middle) < 20.0).count()
    };
    let (home, wild) = (around(53.0), around(-36.0));
    assert!(wild > 2 * home, "{home} at home, {wild} in the wild");
}

#[test]
fn homes_of_a_saved_land_are_known_when_it_comes_back_and_runs_are_alike() {
    let run = || {
        let mut w = land(wild);
        let terra = DimensionId("strata:terra".parse().unwrap());
        w.game.set_world_seed(SEED, &terra);
        build(&mut w, "strata:lantern", 3);
        wait(&mut w, 600);
        let all = places(&w, "strata:zombie");
        (all, w)
    };
    let ((first, _), (second, mut w)) = (run(), run());
    assert!(!first.is_empty());
    assert_eq!(first, second);
    // Unloaded with its lanterns, then read again.
    let calm = w.game.calm_here();
    assert!(calm > 0.0);
    w.game.forget_homes();
    assert_eq!(w.game.calm_here(), 0.0);
    let pos = BlockPos::new(4, 64, 4).column();
    let column = w.loader.column(pos).unwrap().clone();
    w.loader.insert(column);
    wait(&mut w, 2);
    assert_eq!(w.game.calm_here(), calm);
}

#[test]
fn a_pack_without_refuge_has_the_same_monsters_everywhere() {
    let mut w = land(|content| {
        wild(content);
        content.spawning.refuge = Refuge::default();
    });
    build(&mut w, "strata:lantern", 5);
    assert_eq!(w.game.calm_here(), 0.0);
}

#[test]
fn a_home_is_felt_from_its_own_place_and_not_from_the_edge_of_its_section() {
    let mut w = land(wild);
    for x in 0..5 {
        let lantern = block(&w.content, "strata:lantern");
        w.loader.set_block(BlockPos::new(x, 64, 0), lantern);
    }
    wait(&mut w, 20);
    let calm = |x: f64| w.game.calm_at(DVec3::new(x, 64.5, 0.5));
    assert!(calm(38.0) > 0.0);
    assert_eq!(calm(45.0), 0.0, "43 blocks away");
    assert_eq!(calm(-38.0), 0.0);
}
