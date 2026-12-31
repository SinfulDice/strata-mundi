//! What holds in the long run: equipment whose packs changed, numbers learnt with time,
//! blessings longer than their rest, orders given again.

use super::Absence;
use super::aid_tests::{carried, picks_up, put};
use super::order_tests::{ask, camp, camp_with, pet};
use super::species_tests::tamed;
use crate::ecs::{Entity, Rearing};
use crate::game::mind_tests::give_mind;
use crate::game::minds::Blow;
use crate::game::mob_tests::{fill, spawn};
use crate::game::mobs::raise_tests::{dropped, give, item, tend};
use crate::game::tests::{World, wait};
use crate::game::vitals_tests::place_body;
use crate::save::SavedValue;
use glam::DVec3;
use strata_core::companion::Order;
use strata_core::content::Content;
use strata_core::inventory::ItemStack;
use strata_core::survival::engine;
use strata_core::upgrade::{Effect, StatOp, with_upgrade};
use strata_protocol::ServerMessage;

const ARMOR: &str = "strata:iron_companion_armor";
const COLLAR: &str = "strata:gold_collar";
const COAL: &str = "strata:coal";

fn wear(w: &mut World, one: Entity, name: &str) {
    give(w, name, 1);
    assert!(tend(w, one), "{name}");
    wait(w, 3);
}

fn wears(content: &mut Content, places: &[&str]) {
    let wolf = content.entities.key(&"strata:wolf".parse().unwrap());
    let kind = content.livestock.get_mut(&wolf.unwrap()).unwrap();
    let companion = kind.taming.as_mut().unwrap().companion.as_mut().unwrap();
    companion.wears = places.iter().map(|place| place.parse().unwrap()).collect();
}

/// A wolf in armour and collar, saved, then back in a world whose packs let wolves wear
/// `places`.
fn moved(places: &[&str]) -> (World, Entity) {
    let mut before = camp();
    let wolf = pet(&mut before, 8.5);
    wear(&mut before, wolf, ARMOR);
    wear(&mut before, wolf, COLLAR);
    let (_, saved) = before.game.saved_mob(wolf).unwrap();
    let mut w = camp_with(|content| wears(content, places));
    let wolf = w.game.wake_mob(&saved).unwrap();
    (w, wolf)
}

fn worn(w: &World, one: Entity) -> Vec<Option<String>> {
    let slots = &w.game.ecs.mobs.get(one).unwrap().tack.worn.slots;
    let name = |item| w.content.items.identifier(item).unwrap().to_string();
    let names = slots.iter().map(|slot| slot.as_ref().map(|s| name(s.item)));
    names.collect()
}

fn anywhere(w: &World, name: &str) -> u32 {
    carried(w, name) + u32::from(dropped(w, name))
}

#[test]
fn places_in_another_order_keep_each_piece_where_it_goes() {
    let (w, wolf) = moved(&["strata:companion_collar", "strata:companion_armor"]);
    let there = [Some(COLLAR.to_owned()), Some(ARMOR.to_owned())];
    assert_eq!(worn(&w, wolf), there);
    assert_eq!((anywhere(&w, COLLAR), anywhere(&w, ARMOR)), (0, 0));
}

#[test]
fn a_piece_without_a_place_any_more_is_given_back_once() {
    for places in [&["strata:companion_collar"][..], &[]] {
        let (w, wolf) = moved(places);
        assert_eq!(worn(&w, wolf).len(), places.len());
        assert_eq!(anywhere(&w, ARMOR), 1);
        assert_eq!(anywhere(&w, COLLAR), u32::from(places.is_empty()));
        let (_, again) = w.game.saved_mob(wolf).unwrap();
        let mut last = camp();
        last.game.wake_mob(&again).unwrap();
        assert_eq!(anywhere(&last, ARMOR), 0, "not made twice");
    }
}

#[test]
fn a_share_more_light_counts_the_light_it_has() {
    let mut w = camp_with(|content| {
        let collar = content.items.key(&COLLAR.parse().unwrap()).unwrap();
        let collar = content.harnesses.get_mut(&collar).unwrap();
        collar.effects.push(Effect::Stat {
            stat: "strata:companion_glow".parse().unwrap(),
            op: StatOp::Percent,
            value: 10.0,
        });
    });
    let firefly = tamed(&mut w, "strata:giant_firefly", [8.5, 64.0, 6.5]);
    wear(&mut w, firefly, COLLAR);
    let mob = w.game.ecs.mobs.get(firefly).unwrap();
    let glow = w.game.rules.entity(mob.kind).unwrap().glow;
    assert_eq!((glow, mob.tack.brighter), (13, 1));
}

#[test]
fn told_again_to_attack_it_tries_again_as_long() {
    let mut w = camp();
    let wolf = pet(&mut w, 8.5);
    fill(&mut w, [6, 64, 1], [10, 67, 4], "strata:glass");
    fill(&mut w, [7, 64, 2], [9, 66, 3], "strata:air");
    let cow = spawn(&mut w, "strata:cow", [8.5, 64.0, 3.0]);
    w.game.order_mob(cow, true);
    let holds = |w: &mut World, ticks: u32| {
        (0..ticks).all(|_| {
            wait(w, 1);
            w.game.rearing(wolf).unwrap().target == Some(cow)
        })
    };
    ask(&mut w, Some(wolf), Order::Attack, Some(cow));
    assert!(holds(&mut w, 90));
    ask(&mut w, Some(wolf), Order::Attack, Some(cow));
    assert!(holds(&mut w, 90), "the time it already lost does not count");
    assert!(!holds(&mut w, 400));
}

#[test]
fn a_number_found_out_shows_on_the_open_screen() {
    let mut w = camp();
    let wolf = pet(&mut w, 8.5);
    wear(&mut w, wolf, ARMOR);
    w.game.ecs.mobs.get_mut(wolf).unwrap().rearing.known = 0;
    assert!(w.game.open_mount(&w.loader, wolf));
    w.game.take_messages();
    let sheets = |w: &mut World| {
        let told = w.game.take_messages().into_iter();
        told.filter(|message| matches!(message, ServerMessage::MountSheet(_)))
            .count()
    };
    w.game.learn_of(wolf, Rearing::HEALTH);
    assert_eq!(sheets(&mut w), 1);
    w.game.learn_of(wolf, Rearing::HEALTH);
    assert_eq!(sheets(&mut w), 0, "nothing new");
}

#[test]
fn what_it_wears_is_understood_with_time() {
    let mut w = camp();
    let wolf = pet(&mut w, 8.5);
    wear(&mut w, wolf, ARMOR);
    let armor = item(&w, ARMOR);
    let known = |w: &World| {
        let studies = w.game.ecs.studies.get(w.game.player).unwrap();
        studies.studied.contains(&armor)
    };
    let rules = std::sync::Arc::clone(&w.game.rules.knowledge);
    for _ in 0..rules.uses_to_learn {
        assert!(!known(&w));
        w.game.tick = w
            .game
            .tick
            .next_multiple_of(u64::from(rules.worn_ticks_per_use));
        w.game.knowledge_tick();
        w.game.tick += 1;
    }
    assert!(known(&w));
}

#[test]
fn away_it_is_as_healthy_as_it_left() {
    let mut w = camp();
    let wolf = pet(&mut w, 8.5);
    wear(&mut w, wolf, COLLAR);
    let health = w.game.ecs.healths.get_mut(wolf).unwrap();
    health.current = health.max / 2.0;
    let (current, most) = (health.current, health.max);
    let share = |w: &World| w.game.companions_view().list[0].health;
    let here = share(&w);
    let (_, saved) = w.game.saved_mob(wolf).unwrap();
    assert!(w.game.leave_for_owner(wolf));
    assert_eq!((share(&w), w.game.companions.away[0].most), (here, most));
    w.game.companions.away.clear();
    w.game.restore_companions(vec![(saved, Absence::PutAway)]);
    assert_eq!((share(&w), current / most), (here, 0.5));
}

#[test]
fn things_there_is_no_room_for_do_not_hide_the_one_there_is() {
    let mut w = camp();
    tamed(&mut w, "strata:ferret", [8.5, 64.0, 6.5]);
    let stick = ItemStack::new(item(&w, "strata:stick"), 64, &w.game.rules);
    (w.game).with_inventory(
        |inventory, rules| {
            while inventory.give(stick.clone(), rules).is_none() {}
        },
    );
    let coal = ItemStack::new(item(&w, COAL), 60, &w.game.rules);
    (w.game).with_inventory(|inventory, _| inventory.slots.slots[3] = Some(coal));
    for _ in 0..30 {
        put(&mut w, "strata:dirt", [12.5, 64.0, 8.5]);
    }
    put(&mut w, COAL, [14.5, 64.0, 8.5]);
    wait(&mut w, 300);
    assert_eq!(carried(&w, COAL), 63);
}

#[test]
fn an_owner_who_jumps_gets_what_is_brought() {
    let mut w = camp();
    tamed(&mut w, "strata:ferret", [8.5, 64.0, 6.5]);
    put(&mut w, COAL, [17.5, 64.0, 8.5]);
    picks_up(&mut w);
    let mut fallen = 0;
    let mut jumps = 0;
    for _ in 0..200 {
        let player = w.game.player;
        let body = w.game.ecs.bodies.get_mut(player).unwrap();
        if body.on_ground {
            jumps += 1;
            (body.velocity.y, body.on_ground) = (9.0, false);
        }
        wait(&mut w, 1);
        let lies = (w.game.ecs.drops.iter()).any(|(_, drop)| drop.carrier.is_none());
        fallen += u32::from(lies);
        if carried(&w, COAL) == 3 {
            break;
        }
    }
    assert!(jumps > 1);
    assert_eq!((carried(&w, COAL), fallen), (3, 0));
}

#[test]
fn a_blow_that_another_made_vain_still_reached_them() {
    let mut w = camp();
    let wolf = pet(&mut w, 8.5);
    let cow = spawn(&mut w, "strata:cow", [8.5, 64.0, 5.3]);
    w.game.order_mob(cow, true);
    ask(&mut w, Some(wolf), Order::Attack, Some(cow));
    let player = w.game.player;
    for _ in 0..240 {
        w.game.ecs.healths.get_mut(cow).unwrap().current = 10.0;
        let there = w.game.ecs.bodies.get_mut(cow).unwrap();
        (there.position, there.velocity) = (DVec3::new(8.5, 64.0, 5.3), DVec3::ZERO);
        // Someone else always strikes harder first.
        w.game.land_blow(Blow {
            target: cow,
            by: player,
            from: DVec3::new(8.5, 64.0, 8.5),
            kind: &engine("attack"),
            damage: 6.0,
            push: 0.0,
        });
        wait(&mut w, 1);
        assert_eq!(w.game.rearing(wolf).unwrap().target, Some(cow));
    }
}

#[test]
fn an_owner_on_a_ladder_for_a_moment_gets_what_is_brought() {
    let mut w = camp();
    tamed(&mut w, "strata:ferret", [8.5, 64.0, 6.5]);
    put(&mut w, COAL, [17.5, 64.0, 8.5]);
    picks_up(&mut w);
    for _ in 0..100 {
        place_body(&mut w, DVec3::new(8.5, 69.0, 8.5));
        wait(&mut w, 1);
        let mut drops = w.game.ecs.drops.iter();
        assert!(drops.all(|(_, drop)| drop.carrier.is_some()));
    }
    place_body(&mut w, DVec3::new(8.5, 64.0, 8.5));
    wait(&mut w, 100);
    assert_eq!(carried(&w, COAL), 3);
}

#[test]
fn a_piece_of_a_pack_that_is_gone_waits_beside_the_one_that_took_its_place() {
    let mut before = camp();
    let wolf = pet(&mut before, 8.5);
    wear(&mut before, wolf, ARMOR);
    let (_, mut saved) = before.game.saved_mob(wolf).unwrap();
    let mut pieces = saved.data.0.values_mut().filter_map(|value| match value {
        SavedValue::Stacks(slots) => slots.iter_mut().flatten().next(),
        _ => None,
    });
    pieces.next().unwrap().item = "other:mithril".parse().unwrap();
    let mut w = camp();
    let wolf = w.game.wake_mob(&saved).unwrap();
    wear(&mut w, wolf, ARMOR);
    for _ in 0..2 {
        let (_, again) = w.game.saved_mob(wolf).unwrap();
        let stacks = again.data.0.values().filter_map(|value| match value {
            SavedValue::Stacks(slots) => Some(slots.iter().flatten()),
            _ => None,
        });
        let names: Vec<_> = stacks.flatten().map(|one| one.item.to_string()).collect();
        assert_eq!(names, [ARMOR, "other:mithril"]);
    }
}

const HEAL: &str = r#"(does: Bless((whom: [Owner], effect: "strata:healing", seconds: 4, within: 8, rest: 4)), weight: 50, pause: (1, 1))"#;
const TAUNT: &str =
    "(does: Taunt((whom: [Foe], within: 10, seconds: 4, rest: 4)), weight: 60, pause: (1, 1))";

/// A wolf of this mind whose harness makes what it gives last 5.8 seconds.
fn lasting(mind: &'static str, upgrade: &str) -> World {
    let mut w = camp_with(move |content| give_mind(content, "strata:wolf", &[mind]));
    let wolf = pet(&mut w, 7.5);
    let harness = item(&w, "strata:companion_harness");
    let harness = ItemStack::new(harness, 1, &w.game.rules);
    let harness = with_upgrade(&harness, &upgrade.parse().unwrap(), 3);
    let tack = &mut w.game.ecs.mobs.get_mut(wolf).unwrap().tack;
    tack.worn.slots = vec![None, None, Some(harness)];
    assert!(w.game.open_mount(&w.loader, wolf));
    w
}

#[test]
fn a_gift_made_longer_is_not_given_again_before_its_end() {
    let mut w = lasting(HEAL, "strata:companion_song");
    let player = w.game.player;
    w.game.ecs.healths.get_mut(player).unwrap().current = 5.0;
    let given = |w: &World| !w.game.ecs.effects.get(player).unwrap().0.is_empty();
    assert!((0..100).any(|_| {
        wait(&mut w, 1);
        given(&w)
    }));
    w.game.ecs.effects.get_mut(player).unwrap().0.clear();
    for _ in 0..110 {
        wait(&mut w, 1);
        w.game.ecs.healths.get_mut(player).unwrap().current = 5.0;
        assert!(!given(&w));
    }
}

#[test]
fn a_provocation_made_longer_is_not_renewed_before_its_end() {
    let mut w = lasting(TAUNT, "strata:companion_provocation");
    let zombie = spawn(&mut w, "strata:zombie", [8.5, 64.0, 13.5]);
    w.game.order_mob(zombie, true);
    w.game.settled_from = 0;
    let player = w.game.player;
    w.game.offend(zombie, player);
    let drawn = |w: &World| {
        let thoughts = w.game.ecs.thoughts.get(zombie).unwrap();
        thoughts.provoked.is_some()
    };
    assert!((0..100).any(|_| {
        wait(&mut w, 1);
        drawn(&w)
    }));
    w.game.ecs.thoughts.get_mut(zombie).unwrap().provoked = None;
    for _ in 0..110 {
        wait(&mut w, 1);
        assert!(!drawn(&w));
    }
}
