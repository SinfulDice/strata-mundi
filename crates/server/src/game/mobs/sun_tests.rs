//! Who the sun burns, and what keeps from it.

use crate::ecs::Entity;
use crate::game::mind_tests::awaken;
use crate::game::mob_tests::{field_with, fill, spawn};
use crate::game::tests::{World, set_burning, wait};
use crate::game::*;
use strata_core::survival::engine;
use strata_protocol::EntityAction;

const PLACE: [f64; 3] = [8.5, 64.0, 8.5];

/// One of `species` by day, held where it is, the player in creative away from it.
fn outside(species: &str) -> (World, Entity) {
    let mut w = field_with(|content| {
        set_burning(content, true);
    });
    w = awaken(w, [-12.5, 64.0, -12.5]);
    w.game.set_mode(GameMode::Creative);
    let mob = spawn(&mut w, species, PLACE);
    w.game.daylight = 1.0;
    (w, mob)
}

/// Health it lost in `ticks`.
fn harm(w: &mut World, mob: Entity, ticks: u32) -> f32 {
    let health = |w: &World| w.game.ecs.healths.get(mob).map_or(0.0, |h| h.current);
    let before = health(w);
    wait(w, ticks);
    before - health(w)
}

#[test]
fn the_sun_burns_a_zombie_to_death_and_not_a_skeleton_nor_a_cow() {
    let (mut w, zombie) = outside("strata:zombie");
    assert!(harm(&mut w, zombie, 100) >= 3.0);
    let burns = |message: &ServerMessage| {
        matches!(
            message,
            ServerMessage::EntityActed {
                action: EntityAction::Burn,
                ..
            }
        )
    };
    assert!(w.game.take_messages().iter().any(burns), "it shows");
    wait(&mut w, 500);
    assert!(w.game.ecs.mobs.get(zombie).is_none());
    for species in ["strata:skeleton", "strata:cow"] {
        let (mut w, mob) = outside(species);
        assert_eq!(harm(&mut w, mob, 200), 0.0, "{species}");
    }
}

#[test]
fn night_a_roof_water_and_a_cap_keep_it_from_burning() {
    let (mut w, zombie) = outside("strata:zombie");
    w.game.daylight = 0.0;
    assert_eq!(harm(&mut w, zombie, 200), 0.0, "night");

    let (mut w, zombie) = outside("strata:zombie");
    fill(&mut w, [-2, 68, -2], [20, 68, 20], "strata:stone");
    assert_eq!(harm(&mut w, zombie, 200), 0.0, "roof");

    let (mut w, zombie) = outside("strata:zombie");
    fill(&mut w, [6, 64, 6], [11, 65, 11], "strata:stone");
    fill(&mut w, [8, 64, 8], [8, 65, 8], "strata:air");
    fill(&mut w, [8, 64, 8], [8, 64, 8], "strata:water");
    assert!(harm(&mut w, zombie, 200) < 1.5, "water");

    let (mut w, zombie) = outside("strata:zombie");
    let cap = w.content.items.key(&"strata:leather_cap".parse().unwrap());
    w.game.put_helmet_on(zombie, cap.unwrap());
    assert_eq!(harm(&mut w, zombie, 200), 0.0, "cap");
}

#[test]
fn the_shade_puts_it_out_in_the_end() {
    let (mut w, zombie) = outside("strata:zombie");
    wait(&mut w, 30);
    assert!(
        w.game
            .ecs
            .effects
            .get(zombie)
            .unwrap()
            .has(&engine("burning"))
    );
    fill(&mut w, [-16, 70, -16], [31, 70, 31], "strata:stone");
    wait(&mut w, 100);
    assert_eq!(harm(&mut w, zombie, 200), 0.0);
}

#[test]
fn its_cap_is_seen_saved_and_left_behind() {
    let (mut w, zombie) = outside("strata:zombie");
    let cap = w
        .content
        .items
        .key(&"strata:leather_cap".parse().unwrap())
        .unwrap();
    w.game.put_helmet_on(zombie, cap);
    wait(&mut w, 2);
    let seen = |message: &ServerMessage| match message {
        ServerMessage::EntitySpawned(state) => state.looks.helmet == Some(cap),
        ServerMessage::EntityLooks { looks, .. } => looks.helmet == Some(cap),
        _ => false,
    };
    assert!(w.game.take_messages().iter().any(seen));
    let (_, saved) = w.game.saved_mob(zombie).unwrap();
    let again = w.game.wake_mob(&saved).unwrap();
    assert_eq!(w.game.ecs.mobs.get(again).unwrap().helmet, Some(cap));
    let left = w.game.remains_of(again);
    assert_eq!(left.iter().filter(|stack| stack.item == cap).count(), 1);
}

#[test]
fn the_pack_burns_the_zombie_and_only_it() {
    let packs = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../assets/packs");
    let packs = strata_core::pack::PackSet::discover(&packs, &mut Vec::new());
    let content = strata_core::content::Content::load(&packs, &Default::default()).0;
    let burnt = (content.entities.iter())
        .filter(|(_, _, kind)| kind.mob.is_some_and(|mob| mob.burns))
        .map(|(_, id, _)| id.to_string());
    assert_eq!(burnt.collect::<Vec<_>>(), ["strata:zombie"]);
}

#[test]
fn some_come_with_a_cap() {
    let (w, _) = outside("strata:zombie");
    let kind = w.content.entities.key(&"strata:zombie".parse().unwrap());
    let rules = &w.content.spawning.rules;
    let rule = rules.iter().find(|rule| Some(rule.kind) == kind).unwrap();
    assert!(rule.helmets.draw(0.0).is_some());
    assert!(rule.helmets.draw(0.5).is_none());
}

/// What ten zombies leave, held on this ground and killed by the sun, `strike` being done to
/// each every second.
fn left_on(ground: &str, strike: impl Fn(&mut World, Entity)) -> u32 {
    let mut left = 0;
    for turn in 0..10 {
        let (mut w, zombie) = outside("strata:zombie");
        fill(&mut w, [-16, 63, -16], [31, 63, 31], ground);
        w.game.tick += turn;
        for _ in 0..40 {
            strike(&mut w, zombie);
            wait(&mut w, 20);
        }
        assert!(w.game.ecs.mobs.get(zombie).is_none());
        left += (w.game.ecs.drops.iter())
            .map(|(_, drop)| u32::from(drop.stack.count))
            .sum::<u32>();
    }
    left
}

#[test]
fn what_the_sun_kills_leaves_something_only_on_ground_someone_laid() {
    let alone = |_: &mut World, _| {};
    assert_eq!(left_on("strata:grass_block", alone), 0);
    assert!(left_on("strata:cobblestone", alone) > 0);
}

#[test]
fn a_blow_of_the_player_earns_what_it_leaves() {
    let struck = |w: &mut World, zombie| w.game.mob_struck(zombie, glam::DVec3::ZERO);
    assert!(left_on("strata:grass_block", struck) > 0);
}

#[test]
fn a_chest_or_a_furnace_underfoot_is_ground_someone_laid() {
    for ground in ["strata:chest", "strata:furnace", "strata:crafting_table"] {
        let (mut w, _) = outside("strata:cow");
        fill(&mut w, [2, 64, 2], [14, 64, 14], ground);
        let zombie = spawn(&mut w, "strata:zombie", [8.5, 65.0, 8.5]);
        wait(&mut w, 40);
        assert!(
            w.game.ecs.mobs.get(zombie).unwrap().sun.unwrap().on_built,
            "{ground}"
        );
    }
}

#[test]
fn another_fire_or_a_companion_s_bite_is_not_the_sun_alone() {
    let (mut w, zombie) = outside("strata:zombie");
    wait(&mut w, 30);
    let kill = |w: &mut World| {
        w.game.ecs.healths.get_mut(zombie).unwrap().current = 0.0;
        w.game.note_burnt(zombie, &engine("burning"));
        w.game.is_scorched(w.game.ecs.mobs.get(zombie).unwrap())
    };
    let sun = |w: &mut World| {
        w.game
            .ecs
            .mobs
            .get_mut(zombie)
            .unwrap()
            .sun
            .as_mut()
            .unwrap()
            .fatal = false
    };
    let lava = strata_core::survival::EffectGrant {
        effect: engine("burning"),
        seconds: 8.0,
        strength: 1.0,
    };
    w.game.note_lit(zombie, &lava);
    assert!(!kill(&mut w), "the lava did it");
    w.game.ecs.mobs.get_mut(zombie).unwrap().lit_until = 0;
    sun(&mut w);
    assert!(kill(&mut w), "the sun did it");
    w.game.ecs.mobs.get_mut(zombie).unwrap().bitten = Some(w.game.tick);
    let mob = w.game.ecs.mobs.get(zombie).unwrap();
    assert!(!w.game.is_scorched(mob), "a companion fought it");
}

#[test]
fn in_the_air_the_last_ground_counts() {
    let (mut w, zombie) = outside("strata:zombie");
    fill(&mut w, [-16, 63, -16], [31, 63, 31], "strata:cobblestone");
    wait(&mut w, 25);
    let built = |w: &World| w.game.ecs.mobs.get(zombie).unwrap().sun.unwrap();
    let before = built(&w);
    assert!(before.on_built);
    // Thrown up, the next look finds it in the air.
    for _ in 0..25 {
        let body = w.game.ecs.bodies.get_mut(zombie).unwrap();
        (body.position.y, body.velocity) = (70.0, glam::DVec3::ZERO);
        body.on_ground = false;
        w.game.ecs.mobs.get_mut(zombie).unwrap().rest = None;
        wait(&mut w, 1);
    }
    assert!(built(&w).tick > before.tick && built(&w).on_built);
}

#[test]
fn the_journal_tells_once_why_nothing_is_left() {
    let (mut w, zombie) = outside("strata:zombie");
    let note = engine("sunburnt");
    for mob in [zombie, spawn(&mut w, "strata:zombie", PLACE)] {
        w.game.set_mode(GameMode::Survival);
        w.game.ecs.healths.get_mut(mob).unwrap().current = 1.0;
        for _ in 0..200 {
            wait(&mut w, 1);
            if w.game.ecs.mobs.get(mob).is_none() {
                break;
            }
        }
        assert!(w.game.ecs.mobs.get(mob).is_none());
    }
    let written = w.game.journal.iter().filter(|line| **line == note).count();
    assert_eq!(written, 1);
}
