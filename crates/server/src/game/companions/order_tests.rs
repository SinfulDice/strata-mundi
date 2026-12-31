//! Orders, who is attacked and who never is, and how many go along.

use crate::ecs::Entity;
use crate::game::mind_tests::doing;
use crate::game::mob_tests::{body, field, field_with, fill, spawn};
use crate::game::mobs::raise_tests::{give, ranch, tend};
use crate::game::tests::{World, wait};
use crate::game::vitals_tests::place_body;
use glam::DVec3;
use strata_core::advancement::Event;
use strata_core::companion::Order;
use strata_core::content::Content;
use strata_core::id::Identifier;
use strata_core::survival::engine;
use strata_protocol::{CompanionKey, CompanionRequest, GameMode, ServerMessage};

/// Nobody hunts nor strolls far: what they do comes from their orders.
pub(super) fn camp() -> World {
    camp_with(|_| {})
}

pub(super) fn camp_with(edit: impl FnOnce(&mut Content)) -> World {
    let mut w = ranch(field_with(edit));
    w.game.set_mode(GameMode::Survival);
    place_body(&mut w, DVec3::new(8.5, 64.0, 8.5));
    wait(&mut w, 5);
    w
}

/// A tame wolf beside the player.
pub(super) fn pet(w: &mut World, x: f64) -> Entity {
    let wolf = spawn(w, "strata:wolf", [x, 64.0, 6.5]);
    w.game.give_owner(wolf);
    wolf
}

pub(super) fn health(w: &World, one: Entity) -> f32 {
    w.game
        .ecs
        .healths
        .get(one)
        .map_or(0.0, |health| health.current)
}

pub(super) fn ask(w: &mut World, whom: Option<Entity>, order: Order, target: Option<Entity>) {
    w.game.companion_request(CompanionRequest::Order {
        whom: whom.map(|one| CompanionKey::Here(one.net())),
        order,
        target: target.map(Entity::net),
    });
}

pub(super) fn notices(w: &mut World) -> Vec<String> {
    (w.game.take_messages().into_iter())
        .filter_map(|message| match message {
            ServerMessage::Notice(told) => Some(told.key),
            _ => None,
        })
        .collect()
}

#[test]
fn the_fourth_waits_and_gets_up_once_there_is_room() {
    let mut w = camp();
    let pets: Vec<Entity> = (0..4).map(|x| pet(&mut w, 5.5 + f64::from(x))).collect();
    let orders = |w: &World| pets.iter().map(|&p| w.game.order_of(p)).collect::<Vec<_>>();
    let (go, stay) = (Order::Follow, Order::Stay);
    assert_eq!(orders(&w), [go, go, go, stay]);
    assert!(notices(&mut w).contains(&"companion-waits".to_owned()));
    ask(&mut w, Some(pets[3]), Order::Defend, None);
    assert_eq!(orders(&w), [go, go, go, stay]);
    assert_eq!(notices(&mut w), ["companion-limit"]);
    ask(&mut w, Some(pets[0]), Order::Stay, None);
    ask(&mut w, Some(pets[3]), Order::Defend, None);
    assert_eq!(orders(&w), [stay, go, go, Order::Defend]);
    w.game.set_companion_limit(Some(1));
    wait(&mut w, 25);
    assert_eq!(orders(&w).iter().filter(|&&order| order != stay).count(), 1);
}

#[test]
fn a_right_click_is_the_order_to_wait_or_to_follow() {
    let mut w = camp();
    let wolf = pet(&mut w, 8.5);
    ask(&mut w, Some(wolf), Order::Defend, None);
    assert!(tend(&mut w, wolf));
    assert_eq!(w.game.order_of(wolf), Order::Stay);
    assert!(tend(&mut w, wolf));
    assert_eq!(w.game.order_of(wolf), Order::Follow);
}

#[test]
fn an_order_to_all_is_for_those_that_go_along_or_else_for_those_seated_near() {
    let mut w = camp();
    let (one, two) = (pet(&mut w, 7.5), pet(&mut w, 9.5));
    ask(&mut w, Some(two), Order::Stay, None);
    ask(&mut w, None, Order::Defend, None);
    assert_eq!(w.game.order_of(one), Order::Defend);
    assert_eq!(w.game.order_of(two), Order::Stay);
    ask(&mut w, None, Order::Stay, None);
    ask(&mut w, None, Order::StandBack, None);
    for pet in [one, two] {
        assert_eq!(w.game.order_of(pet), Order::StandBack);
    }
}

#[test]
fn sent_after_one_it_attacks_it_then_takes_its_order_again() {
    let mut w = camp();
    w.game.monsters = false;
    let wolf = pet(&mut w, 8.5);
    ask(&mut w, Some(wolf), Order::Attack, None);
    assert_eq!(notices(&mut w).last().unwrap(), "companion-no-target");
    ask(&mut w, Some(wolf), Order::Defend, None);
    let cow = spawn(&mut w, "strata:cow", [13.5, 64.0, 8.5]);
    let other = spawn(&mut w, "strata:cow", [11.5, 64.0, 11.5]);
    ask(&mut w, Some(wolf), Order::Attack, Some(cow));
    wait(&mut w, 600);
    assert_eq!((health(&w, cow), health(&w, other)), (0.0, 10.0));
    let rearing = w.game.rearing(wolf).unwrap();
    assert_eq!((rearing.order, rearing.target), (Order::Defend, None));
}

#[test]
fn nobody_sends_it_against_those_with_an_owner_or_raised_nor_too_far() {
    let mut w = camp();
    let (wolf, other) = (pet(&mut w, 7.5), pet(&mut w, 9.5));
    let raised = spawn(&mut w, "strata:cow", [12.5, 64.0, 8.5]);
    w.game.ecs.mobs.get_mut(raised).unwrap().keep();
    let far = spawn(&mut w, "strata:cow", [-20.5, 64.0, 8.5]);
    let player = w.game.player;
    for target in [other, raised, far, player] {
        ask(&mut w, Some(wolf), Order::Attack, Some(target));
        assert_eq!(notices(&mut w).last().unwrap(), "companion-spares");
        assert_eq!(w.game.rearing(wolf).unwrap().target, None);
    }
}

#[test]
fn it_lets_go_of_one_that_leads_it_too_far_from_its_owner() {
    let mut w = camp();
    w.game.monsters = false;
    let wolf = pet(&mut w, 8.5);
    let zombie = spawn(&mut w, "strata:zombie", [12.5, 64.0, 8.5]);
    ask(&mut w, Some(wolf), Order::Attack, Some(zombie));
    assert_eq!(w.game.rearing(wolf).unwrap().target, Some(zombie));
    w.game.ecs.bodies.get_mut(zombie).unwrap().position = DVec3::new(-26.5, 64.0, 8.5);
    wait(&mut w, 12);
    assert_eq!(w.game.rearing(wolf).unwrap().target, None);
}

#[test]
fn told_to_defend_it_goes_for_a_danger_near_and_told_to_follow_it_waits_for_a_blow() {
    for order in [Order::Follow, Order::Defend, Order::StandBack, Order::Stay] {
        let mut w = camp();
        let wolf = pet(&mut w, 8.5);
        ask(&mut w, Some(wolf), order, None);
        // It strikes nobody by itself.
        let zombie = spawn(&mut w, "strata:zombie", [13.5, 64.0, 8.5]);
        w.game.order_mob(zombie, true);
        wait(&mut w, 200);
        let bitten = health(&w, zombie) < 20.0;
        assert_eq!(bitten, order == Order::Defend, "{order:?}");
    }
}

#[test]
fn standing_back_it_bites_nobody_even_struck() {
    let mut w = camp();
    let wolf = pet(&mut w, 8.5);
    ask(&mut w, Some(wolf), Order::StandBack, None);
    let zombie = spawn(&mut w, "strata:zombie", [10.5, 64.0, 7.5]);
    w.game.order_mob(zombie, true);
    let player = w.game.player;
    w.game.offend(wolf, zombie);
    w.game.offend(player, zombie);
    wait(&mut w, 60);
    assert_eq!(health(&w, zombie), 20.0);
    let away = body(&w, wolf).position.distance(body(&w, zombie).position);
    assert!(away > 4.0, "{away}, {}", doing(&w, wolf));
}

#[test]
fn it_leaves_all_in_peace_for_an_owner_who_only_watches_or_is_dead() {
    for watches in [true, false] {
        let mut w = camp();
        let wolf = pet(&mut w, 8.5);
        ask(&mut w, Some(wolf), Order::Defend, None);
        let zombie = spawn(&mut w, "strata:zombie", [13.5, 64.0, 8.5]);
        w.game.order_mob(zombie, true);
        let player = w.game.player;
        w.game.offend(player, zombie);
        match watches {
            true => {
                w.game.set_mode(GameMode::Spectator);
            }
            false => {
                w.game.ecs.healths.get_mut(player).unwrap().current = 0.0;
            }
        }
        wait(&mut w, 200);
        assert_eq!(health(&w, zombie), 20.0, "watches: {watches}");
        ask(&mut w, Some(wolf), Order::Stay, None);
        assert_eq!(w.game.order_of(wolf), Order::Defend, "nobody to obey");
    }
}

#[test]
fn a_pup_takes_no_order_and_counts_for_nothing() {
    let mut w = camp();
    for x in 0..3 {
        pet(&mut w, 6.5 + f64::from(x));
    }
    let pup = spawn(&mut w, "strata:wolf", [9.5, 64.0, 6.5]);
    assert!(w.game.make_young(pup));
    w.game.give_owner(pup);
    assert_eq!(w.game.order_of(pup), Order::Follow);
    assert!(!w.game.is_companion(pup));
    // Grown up, it is one too many.
    w.game.rearing_mut(pup).unwrap().grown_at = Some(1);
    wait(&mut w, 45);
    let seated = |w: &World| {
        let mobs = w.game.ecs.mobs.iter();
        mobs.filter(|(_, mob)| mob.rearing.order == Order::Stay)
            .count()
    };
    assert_eq!(seated(&w), 1);
}

#[test]
fn the_first_teaches_the_whistle() {
    let mut w = ranch(field());
    let recipe: Identifier = "strata:whistle".parse().unwrap();
    let recipe = w.content.recipes.key(&recipe).unwrap();
    let made = |name: &str| w.content.items.key(&name.parse().unwrap()).unwrap();
    let (log, planks) = (made("strata:oak_log"), made("strata:oak_planks"));
    let table = made("strata:crafting_table");
    w.game.progress(Event::Holding(&[log].into()));
    w.game.progress(Event::Crafted(planks));
    w.game.progress(Event::Crafted(table));
    assert!(!w.game.known_recipes().contains(&recipe));
    let wolf = spawn(&mut w, "strata:wolf", [8.5, 64.0, 7.0]);
    place_body(&mut w, DVec3::new(8.5, 64.0, 8.5));
    give(&mut w, "strata:mutton", 10);
    while !w.game.is_tame(wolf) {
        assert!(tend(&mut w, wolf));
    }
    wait(&mut w, 40);
    assert!(w.game.known_recipes().contains(&recipe));
}

#[test]
fn every_companion_of_the_packs_has_the_mind_of_its_role() {
    use strata_core::companion::Role;
    use strata_core::mind::Brick;
    let w = field();
    let mut seen = 0;
    for (kind, livestock) in &w.content.livestock {
        let role = livestock.taming.as_ref().and_then(|t| t.companion.as_ref());
        let Some(role) = role.map(|companion| companion.role) else {
            continue;
        };
        seen += 1;
        let name = w.content.entities.identifier(*kind).unwrap();
        let mind = w.content.entities.get(*kind).unwrap().mind.clone().unwrap();
        let has = |wanted: fn(&Brick) -> bool| mind.behaviors.iter().any(|(_, b)| wanted(&b.does));
        assert!(has(|brick| matches!(brick, Brick::Sit)), "{name} sits");
        let fits = match role {
            Role::Attacker => mind.fights(),
            Role::Healer => has(|brick| matches!(brick, Brick::Bless(_))),
            Role::Protector => mind.fights() && has(|brick| matches!(brick, Brick::Taunt(_))),
            Role::Helper => true,
        };
        assert!(fits, "{name} is no {}", role.name());
    }
    assert!(seen > 0);
}

#[test]
fn it_gives_up_attacking_who_it_sees_but_cannot_reach() {
    let mut w = camp();
    let wolf = pet(&mut w, 8.5);
    fill(&mut w, [5, 64, 1], [11, 66, 5], "strata:glass");
    fill(&mut w, [6, 64, 2], [10, 65, 4], "strata:air");
    let cow = spawn(&mut w, "strata:cow", [8.5, 64.0, 3.5]);
    ask(&mut w, Some(wolf), Order::Attack, Some(cow));
    let target = |w: &World| w.game.rearing(wolf).unwrap().target;
    wait(&mut w, 60);
    assert_eq!(target(&w), Some(cow), "it tries for a while");
    wait(&mut w, 300);
    assert_eq!(target(&w), None);
    assert_eq!(w.game.order_of(wolf), Order::Follow);
}

#[test]
fn it_goes_on_attacking_who_takes_long_to_beat() {
    let mut w = camp();
    let wolf = pet(&mut w, 8.5);
    let cow = spawn(&mut w, "strata:cow", [8.5, 64.0, 4.5]);
    w.game.order_mob(cow, true);
    ask(&mut w, Some(wolf), Order::Attack, Some(cow));
    for _ in 0..30 {
        w.game.ecs.healths.get_mut(cow).unwrap().current = 10.0;
        wait(&mut w, 10);
        assert_eq!(w.game.rearing(wolf).unwrap().target, Some(cow));
    }
}

#[test]
fn a_young_one_won_over_is_welcomed_and_takes_nobodys_place() {
    let mut w = camp();
    for x in 0..3 {
        pet(&mut w, 6.5 + f64::from(x));
    }
    notices(&mut w);
    let told = |w: &World| w.game.statistics().get(&engine("tamed"));
    let before = told(&w);
    let cub = spawn(&mut w, "strata:wolf", [10.5, 64.0, 6.5]);
    w.game.make_young(cub);
    w.game.give_owner(cub);
    assert_eq!(notices(&mut w), ["companion-new"]);
    assert_eq!(told(&w), before + 1);
    assert_eq!(w.game.order_of(cub), Order::Follow);
    // One born of tame parents has an owner, whom nobody congratulates.
    let born = spawn(&mut w, "strata:wolf", [11.5, 64.0, 6.5]);
    w.game.make_young(born);
    w.game.own(born);
    assert!(w.game.is_tame(born) && notices(&mut w).is_empty());
    assert_eq!(told(&w), before + 1);
}

#[test]
fn many_of_them_can_be_called_one_by_one() {
    let mut w = camp();
    w.game.set_companion_limit(Some(0));
    let kind = pet(&mut w, 8.5);
    for _ in 0..20 {
        let one = spawn(&mut w, "strata:wolf", [8.5, 64.0, 6.5]);
        w.game.give_owner(one);
        w.game.faints(one);
    }
    wait(&mut w, 25);
    let list = &w.game.companions.sent.list;
    assert_eq!(list.len(), 21);
    assert_eq!(
        list[20].key,
        CompanionKey::Here(kind.net()),
        "at hand, it comes last"
    );
}
