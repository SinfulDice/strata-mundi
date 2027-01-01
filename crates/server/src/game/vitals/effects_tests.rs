//! Effects on the player and on creatures: who they take hold of, for how long, what they
//! keep from doing, where they come from and what lifts a curse.

use super::*;
use crate::ecs::MoveIntent;
use crate::game::mind_tests::{awaken, minded};
use crate::game::minds::Blow;
use crate::game::mob_tests::{body, field_with, spawn, want};
use crate::game::tests::{World, wait};
use crate::game::vitals_tests::{give_hand, health, id, put_block, set_health, walk};
use strata_core::content::Content;
use strata_core::coords::BlockPos;
use strata_core::physics::MoveInput;
use strata_core::survival::engine;
use strata_protocol::GameMode;

const HERE: [f64; 3] = [4.5, 64.0, 4.5];
const FAR: [f64; 3] = [12.5, 64.0, 12.5];
const AHEAD: MoveInput = MoveInput {
    wish: [0.0, 1.0],
    yaw: 0.0,
    pitch: 0.0,
    jump: false,
    sneak: false,
    sprint: false,
    toggle_flight: false,
    dash: false,
};

fn grant(effect: &str, seconds: f32) -> EffectGrant {
    EffectGrant {
        effect: id(effect),
        seconds,
        strength: 1.0,
    }
}

fn give(w: &mut World, to: Entity, effect: &str, seconds: f32) -> bool {
    w.game.give_effect(to, &grant(effect, seconds))
}

fn has(w: &World, entity: Entity, effect: &str) -> bool {
    (w.game.ecs.effects.get(entity)).is_some_and(|effects| effects.has(&id(effect)))
}

fn notices(w: &mut World) -> Vec<String> {
    (w.game.take_messages().into_iter())
        .filter_map(|message| match message {
            ServerMessage::Notice(told) => Some(told.key),
            _ => None,
        })
        .collect()
}

/// All that blows may leave, they do.
fn surely(content: &mut Content) {
    for (_, _, entity) in content.entities.iter_mut() {
        if let Some(nature) = &mut entity.nature {
            let nature = std::sync::Arc::make_mut(nature);
            (nature.inflicts.iter_mut()).for_each(|inflict| inflict.chance = 100.0);
        }
    }
    let weapons = content.survival.weapon_effects.values_mut();
    (weapons.flatten()).for_each(|inflict| inflict.chance = 100.0);
}

#[test]
fn some_species_feel_nothing_and_only_players_are_cursed() {
    let mut w = minded(HERE);
    let player = w.game.player;
    let zombie = spawn(&mut w, "strata:zombie", FAR);
    let cow = spawn(&mut w, "strata:cow", FAR);
    assert!(!give(&mut w, zombie, "strata:poison", 5.0));
    assert!(give(&mut w, cow, "strata:poison", 5.0));
    assert!(!give(&mut w, cow, "strata:weary", 5.0), "no way to lift it");
    assert!(give(&mut w, player, "strata:weary", 5.0));
    assert!(!give(&mut w, player, "strata:nothing", 5.0));
    assert_eq!(notices(&mut w), ["curse-struck"]);
}

#[test]
fn poison_never_takes_the_last_point() {
    let mut w = minded(HERE);
    let player = w.game.player;
    set_health(&mut w, 2.5);
    give(&mut w, player, "strata:poison", 10.0);
    wait(&mut w, 200);
    assert_eq!(health(&w), 1.0);
}

#[test]
fn nothing_holds_the_player_for_long_nor_twice_in_a_row() {
    let mut w = minded(HERE);
    let player = w.game.player;
    let mut held = Vec::new();
    for tick in 0..600 {
        let effect = ["strata:stunned", "strata:rooted", "strata:asleep"][tick % 3];
        give(&mut w, player, effect, 60.0);
        wait(&mut w, 1);
        held.push(w.game.is_barred(player, Act::Move));
    }
    let longest = held.split(|held| !held).map(<[bool]>::len).max().unwrap();
    assert!((40..=50).contains(&longest), "2.5 s at most: {longest}");
    let share = held.iter().filter(|held| **held).count() as f32 / held.len() as f32;
    assert!(share < 0.3, "free most of the time: {share}");
}

#[test]
fn stunned_the_player_neither_walks_nor_acts_and_creative_frees_them() {
    let mut w = minded(HERE);
    let player = w.game.player;
    give(&mut w, player, "strata:stunned", 2.0);
    wait(&mut w, 1);
    let from = body(&w, player).position;
    walk(&mut w, AHEAD, 20);
    assert!(from.distance(body(&w, player).position) < 0.01);
    let view = w.game.vitals_view().unwrap();
    assert!(view.held && view.barred == (true, true));
    w.game.set_mode(GameMode::Creative);
    assert!(!w.game.is_barred(player, Act::Move));
    assert!(!give(&mut w, player, "strata:stunned", 2.0));
    w.game.set_mode(GameMode::Survival);
    wait(&mut w, 1);
    walk(&mut w, AHEAD, 20);
    assert!(from.distance(body(&w, player).position) > 1.0);
}

#[test]
fn pain_wakes_who_sleeps_but_not_who_is_stunned() {
    let mut w = minded(HERE);
    let cow = spawn(&mut w, "strata:cow", FAR);
    let other = spawn(&mut w, "strata:cow", FAR);
    give(&mut w, cow, "strata:asleep", 20.0);
    give(&mut w, other, "strata:stunned", 20.0);
    for one in [cow, other] {
        w.game.hurt(one, &engine("fall"), 1.0);
    }
    assert!(!has(&w, cow, "strata:asleep"));
    assert!(has(&w, other, "strata:stunned"));
}

/// How far from the player a zombie still is after 4 seconds.
fn nearest(effect: Option<&str>) -> f64 {
    let mut w = minded(HERE);
    let zombie = spawn(&mut w, "strata:zombie", [4.5, 64.0, 15.5]);
    wait(&mut w, 20);
    if let Some(effect) = effect {
        assert!(give(&mut w, zombie, effect, 4.0), "{effect}");
    }
    wait(&mut w, 60);
    body(&w, zombie).position.distance(DVec3::from(HERE))
}

#[test]
fn a_creature_held_or_slowed_comes_later() {
    let free = nearest(None);
    let slow = nearest(Some("strata:frozen"));
    let stuck = nearest(Some("strata:rooted"));
    assert!(free + 0.5 < slow, "{free} {slow}");
    assert!(slow + 0.5 < stuck, "{slow} {stuck}");
}

#[test]
fn a_scared_creature_runs_away_then_comes_back() {
    let mut w = minded(HERE);
    let spider = spawn(&mut w, "strata:spider", [4.5, 64.0, 7.5]);
    w.game.set_daylight(0.0);
    wait(&mut w, 10);
    let away = |w: &World| body(w, spider).position.distance(DVec3::from(HERE));
    give(&mut w, spider, "strata:afraid", 3.0);
    let before = away(&w);
    wait(&mut w, 50);
    let fled = away(&w);
    assert!(fled > before + 2.5, "{before} {fled}");
    let back = (0..200).any(|_| {
        wait(&mut w, 1);
        away(&w) < 3.0
    });
    assert!(back, "{}", away(&w));
}

#[test]
fn haste_and_slowness_change_the_pace() {
    let pace = |effect: Option<&str>| {
        let mut w = minded([-12.5, 64.0, -12.5]);
        w.game.thinking = false;
        let cow = spawn(&mut w, "strata:cow", [0.5, 64.0, 8.5]);
        if let Some(effect) = effect {
            give(&mut w, cow, effect, 60.0);
        }
        let east = MoveIntent {
            heading: glam::DVec2::X,
            ..MoveIntent::default()
        };
        want(&mut w, cow, east);
        wait(&mut w, 60);
        body(&w, cow).position.x
    };
    let (slow, plain, fast) = (
        pace(Some("strata:slowness")),
        pace(None),
        pace(Some("strata:haste")),
    );
    assert!(slow < plain && plain < fast, "{slow} {plain} {fast}");
}

#[test]
fn a_shield_takes_blows_but_not_what_goes_on_inside() {
    let mut w = minded(HERE);
    let player = w.game.player;
    give(&mut w, player, "strata:shielded", 60.0);
    assert_eq!(w.game.hurt(player, &engine("attack"), 6.0), 0.0);
    assert_eq!(w.game.hurt(player, &engine("bleeding"), 1.0), 1.0);
    wait(&mut w, 20);
    assert_eq!(w.game.hurt(player, &engine("attack"), 6.0), 2.0);
    assert!(!has(&w, player, "strata:shielded"));
}

#[test]
fn a_bite_poisons_and_a_burst_slows() {
    let mut w = awaken(field_with(surely), HERE);
    let player = w.game.player;
    let spider = spawn(&mut w, "strata:spider", FAR);
    let bite = |w: &mut World, by| {
        w.game.land_blow(Blow {
            target: player,
            by,
            from: DVec3::from(FAR),
            kind: &engine("attack"),
            damage: 2.0,
            push: 0.0,
        })
    };
    w.game.set_mode(GameMode::Creative);
    assert_eq!(bite(&mut w, spider), 0.0);
    assert!(!has(&w, player, "strata:poison"), "no harm, no venom");
    w.game.set_mode(GameMode::Survival);
    assert!(bite(&mut w, spider) > 0.0);
    assert!(has(&w, player, "strata:poison"));

    let puffball = spawn(&mut w, "strata:puffball", [6.5, 64.0, 4.5]);
    wait(&mut w, 15);
    w.game.set_off(puffball);
    wait(&mut w, 45);
    assert!(has(&w, player, "strata:slowness"));
    assert!(has(&w, player, "strata:clinging_spores"));
}

#[test]
fn an_axe_makes_bleed_and_a_torch_sets_on_fire() {
    let mut w = awaken(field_with(surely), HERE);
    w.game.thinking = false;
    let cow = spawn(&mut w, "strata:cow", [4.5, 64.0, 6.5]);
    let skeleton = spawn(&mut w, "strata:skeleton", [6.5, 64.0, 4.5]);
    w.game.set_daylight(0.0);
    give_hand(&mut w, "strata:iron_axe", 1);
    for target in [cow, skeleton] {
        w.game.strike(target, false);
    }
    assert!(has(&w, cow, "strata:bleeding"));
    assert!(!has(&w, skeleton, "strata:bleeding"), "bones");
    give_hand(&mut w, "strata:torch", 1);
    wait(&mut w, 20);
    w.game.strike(skeleton, false);
    assert!(has(&w, skeleton, "strata:burning"));
    assert_ne!(w.game.ecs.mobs.get(skeleton).unwrap().lit_until, 0);
}

#[test]
fn the_cold_of_the_grave_yields_to_a_fire_and_spores_to_a_bath() {
    let mut w = minded(HERE);
    let player = w.game.player;
    w.game.survival_options.temperature = false;
    give(&mut w, player, "strata:grave_chill", 0.0);
    wait(&mut w, 400);
    assert!(
        has(&w, player, "strata:grave_chill"),
        "it does not wear off"
    );
    put_block(&mut w, BlockPos::new(6, 64, 4), "strata:campfire");
    w.game.ecs.heat_caches.remove(player);
    w.game.take_messages();
    wait(&mut w, 290);
    assert!(has(&w, player, "strata:grave_chill"), "a while");
    wait(&mut w, 20);
    assert!(!has(&w, player, "strata:grave_chill"));
    assert_eq!(notices(&mut w), ["curse-lifted"]);

    give(&mut w, player, "strata:clinging_spores", 0.0);
    put_block(&mut w, BlockPos::new(4, 64, 4), "strata:water");
    wait(&mut w, 210);
    assert!(!has(&w, player, "strata:clinging_spores"));
}

#[test]
fn a_night_in_bed_lifts_weariness_and_heals_as_before() {
    let mut w = minded(HERE);
    let player = w.game.player;
    give(&mut w, player, "strata:weary", 0.0);
    assert_eq!(w.game.healing_share(player), 0.5);
    set_health(&mut w, 10.0);
    give(&mut w, player, "strata:healing", 2.0);
    w.game.effects_tick(player, false);
    for _ in 0..39 {
        w.game.effects_tick(player, false);
    }
    assert_eq!(health(&w), 11.0, "half of 2");
    let rested = Comfort {
        rested: true,
        ..Comfort::default()
    };
    w.game.lift_curses(player, rested);
    assert_eq!(w.game.healing_share(player), 1.0);
}

#[test]
fn a_disguise_and_invisibility_are_one_thing() {
    let mut w = minded(HERE);
    let player = w.game.player;
    let wolf = spawn(&mut w, "strata:wolf", FAR);
    let seen = |w: &World, followed| w.game.exposure(wolf, player, followed);
    assert_eq!(seen(&w, false), 1.0);
    let head = w.content.items.key(&id("strata:wolf_head")).unwrap();
    let head = strata_core::inventory::ItemStack::new(head, 1, &w.game.rules);
    let inventory = w.game.ecs.inventories.get_mut(player).unwrap();
    inventory.slots.slots[strata_core::inventory::ARMOR.start] = Some(head);
    assert_eq!(seen(&w, false), 0.5, "the head alone");
    give(&mut w, player, "strata:invisible", 30.0);
    assert!((seen(&w, false) - 0.15).abs() < 1e-6, "the better one");
    assert_eq!(seen(&w, true), 1.0, "already followed");
    give(&mut w, player, "strata:clinging_spores", 0.0);
    assert!((seen(&w, true) - 1.4).abs() < 1e-6, "they betray");
}

#[test]
fn a_stunned_mount_goes_nowhere_and_death_leaves_nothing() {
    let mut w = minded(HERE);
    let player = w.game.player;
    let horse = spawn(&mut w, "strata:horse", FAR);
    w.game.ecs.mounts.insert(player, horse);
    assert!(!w.game.is_rooted(player));
    give(&mut w, horse, "strata:stunned", 2.0);
    assert!(w.game.is_rooted(player));
    w.game.ecs.mounts.remove(player);

    give(&mut w, player, "strata:weary", 0.0);
    give(&mut w, player, "strata:poison", 60.0);
    w.game.hurt(player, &engine("void"), 1000.0);
    wait(&mut w, 2);
    assert!(w.game.respawn(&w.loader));
    assert!(w.game.ecs.effects.get(player).unwrap().0.is_empty());
}

#[test]
fn what_a_creature_bears_is_shown_then_forgotten() {
    let mut w = minded(HERE);
    let cow = spawn(&mut w, "strata:cow", FAR);
    give(&mut w, cow, "strata:bleeding", 2.0);
    let bears = |w: &World| w.game.ecs.mobs.get(cow).unwrap().bears[0];
    let shown = bears(&w).unwrap();
    let name = (w.content.survival.effects.keys()).nth(usize::from(shown));
    assert_eq!(name, Some(&id("strata:bleeding")));
    wait(&mut w, 60);
    assert_eq!(bears(&w), None);
}
