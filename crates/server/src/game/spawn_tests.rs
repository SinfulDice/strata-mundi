//! Creatures appearing by themselves: every condition of a rule, the limits, groups, new
//! land, and those that vanish.

#![allow(clippy::unwrap_used)]

use super::mob_tests::{body, spawn};
use super::tests::{World, block, wait, world_with};
use super::*;
use crate::save::SavedValue;
use strata_core::chunk::Column;
use strata_core::content::Content;
use strata_core::coords::{ColumnPos, SECTION_SIZE};
use strata_core::dimension::DimensionId;
use strata_core::mind::in_cone;
use strata_core::spawning::{Habitat, Hours, SpawnRule};

/// Half-width of the ground, in columns.
const REACH: i32 = 6;
const SEED: u64 = 7;
type Edit<'a> = &'a dyn Fn(&mut SpawnRule);

fn rule_of<'a>(content: &'a mut Content, name: &str) -> &'a mut SpawnRule {
    let kind = content.entities.key(&name.parse().unwrap()).unwrap();
    let mut rules = content.spawning.rules.iter_mut();
    rules.find(|rule| rule.kind == kind).unwrap()
}

/// Flat `ground` in the plains (top at y = 64) by night, the player in its middle, looking
/// at the sky; monsters are looked for at every tick, and nobody settles.
fn land_of(ground: &str, edit: impl FnOnce(&mut Content)) -> World {
    let mut w = world_with(|content| {
        for (_, category) in &mut content.spawning.categories {
            category.settles = 0.0;
            category.every = if category.monsters { 0.05 } else { 0.0 };
        }
        edit(content);
    });
    let ground = block(&w.content, ground);
    for pos in square(REACH) {
        w.loader.insert(flat(pos, ground));
    }
    w.game.set_biomes(vec!["strata:plains".parse().unwrap()]);
    let terra = DimensionId("strata:terra".parse().unwrap());
    w.game.set_world_seed(SEED, &terra);
    w.game.set_spawn(DVec3::new(0.0, 400.0, 0.0));
    w.game.set_mode(GameMode::Survival);
    w.game.thinking = false;
    w.game.arriving = false;
    w.game.daylight = 0.0;
    w.game.set_look([0.0, 1.5]);
    w
}

fn land(edit: impl FnOnce(&mut Content)) -> World {
    land_of("strata:grass_block", edit)
}

fn square(reach: i32) -> impl Iterator<Item = ColumnPos> {
    (-reach..=reach).flat_map(move |x| (-reach..=reach).map(move |z| ColumnPos { x, z }))
}

fn flat(pos: ColumnPos, ground: BlockId) -> Column {
    let mut column = Column::empty(pos);
    for (x, z) in (0..16).flat_map(|x| (0..16).map(move |z| (x, z))) {
        column.set(x, 63, z, ground);
    }
    column
}

/// One layer of `name` over the whole land.
fn layer(w: &mut World, y: i32, name: &str) {
    let block = block(&w.content, name);
    let side = REACH * SECTION_SIZE;
    for (x, z) in (-side..side + 16).flat_map(|x| (-side..side + 16).map(move |z| (x, z))) {
        w.loader.set_block(BlockPos::new(x, y, z), block);
    }
}

fn places(w: &World, name: &str) -> Vec<DVec3> {
    let kind = w.content.entities.key(&name.parse().unwrap()).unwrap();
    let ours = w.game.ecs.mobs.iter().filter(|(_, mob)| mob.kind == kind);
    ours.map(|(entity, _)| body(w, entity).position).collect()
}

/// How many zombies come in ten seconds, all of them where the rule wants.
fn come(w: &mut World) -> usize {
    wait(w, 200);
    let player = w.game.player_body().unwrap().position;
    let zombies = places(w, "strata:zombie");
    for at in &zombies {
        let away = at.distance(player);
        assert!((23.9..72.1).contains(&away), "{away} blocks away");
    }
    zombies.len()
}

fn zombies_if(edit: Edit<'_>) -> usize {
    come(&mut land(|content| edit(rule_of(content, "strata:zombie"))))
}

#[test]
fn each_condition_of_a_rule_lets_in_or_keeps_out() {
    let id = |name: &str| vec![name.parse().unwrap()];
    let fits: [Edit<'_>; 7] = [
        &|_| {},
        &|rule| rule.def.biomes = id("strata:plains"),
        &|rule| rule.def.dimensions = id("strata:terra"),
        &|rule| rule.def.heights = (64, 64),
        &|rule| rule.def.hours = Hours::Night,
        &|rule| rule.def.light = (3, 4),
        &|rule| rule.def.light = (0, 15),
    ];
    for (index, edit) in fits.into_iter().enumerate() {
        assert!(zombies_if(edit) > 20, "{index}");
    }
    let wrong: [Edit<'_>; 8] = [
        &|rule| rule.def.biomes = id("strata:desert"),
        &|rule| rule.def.dimensions = id("strata:infernum"),
        &|rule| rule.def.heights = (65, 300),
        &|rule| rule.def.heights = (0, 63),
        &|rule| rule.def.hours = Hours::Day,
        &|rule| rule.def.light = (5, 15),
        &|rule| rule.def.light = (0, 2),
        &|rule| rule.def.habitat = Habitat::Water,
    ];
    for (index, edit) in wrong.into_iter().enumerate() {
        assert_eq!(zombies_if(edit), 0, "{index}");
    }
}

#[test]
fn day_keeps_them_out_but_not_what_likes_it() {
    let mut w = land(|_| {});
    w.game.daylight = 1.0;
    assert_eq!(come(&mut w), 0);
    // The same sky over a roof: a cave.
    layer(&mut w, 80, "strata:stone");
    assert!(come(&mut w) > 20);

    let at = |hours| {
        let mut w = land(|content| {
            let rule = rule_of(content, "strata:zombie");
            (rule.def.light, rule.def.hours) = ((9, 15), hours);
        });
        w.game.daylight = 1.0;
        come(&mut w)
    };
    assert!(at(Hours::Day) > 20);
    assert_eq!(at(Hours::Night), 0);
}

#[test]
fn the_ground_must_be_one_it_wants_with_room_above() {
    let on = |ground: &str, wanted: &str| {
        come(&mut land_of(ground, |content| {
            let wanted = block(content, wanted);
            rule_of(content, "strata:zombie").on = vec![wanted];
            let rule = rule_of(content, "strata:zombie");
            rule.def.on = vec!["strata:sand".parse().unwrap()];
        }))
    };
    assert!(on("strata:sand", "strata:sand") > 20);
    assert_eq!(on("strata:grass_block", "strata:sand"), 0);
    // Without a list: anything full and opaque.
    assert_eq!(come(&mut land_of("strata:glass", |_| {})), 0);
    assert_eq!(come(&mut land_of("strata:stone_slab", |_| {})), 0);

    let mut low = land(|content| {
        rule_of(content, "strata:zombie").def.heights = (64, 64);
    });
    layer(&mut low, 65, "strata:stone");
    assert_eq!(come(&mut low), 0, "one block high");
}

#[test]
fn water_is_for_those_who_live_in_it() {
    let flooded = |habitat| {
        let mut w = land(|content| {
            rule_of(content, "strata:zombie").def.habitat = habitat;
        });
        for y in 64..67 {
            layer(&mut w, y, "strata:water");
        }
        come(&mut w)
    };
    assert_eq!(flooded(Habitat::Ground), 0);
    assert!(flooded(Habitat::Water) > 20);
}

#[test]
fn a_torch_keeps_them_away() {
    let mut w = land(|_| {});
    let torch = BlockPos::new(40, 64, 8);
    let lit = block(&w.content, "strata:torch");
    w.loader.set_block(torch, lit);
    w.game.set_creature_limit(200);
    for _ in 0..20 {
        come(&mut w);
        for at in places(&w, "strata:zombie") {
            let steps = (at.x - 40.5).abs() + (at.z - 8.5).abs();
            assert!(steps >= 8.0, "{steps} steps from the torch");
        }
        let all: Vec<Entity> = w.game.ecs.mobs.iter().map(|(entity, _)| entity).collect();
        all.into_iter().for_each(|entity| w.game.remove_mob(entity));
    }
}

#[test]
fn nobody_appears_before_the_eyes_of_the_player() {
    let mut w = land(|_| {});
    let look = [0.0, 0.0];
    w.game.set_look(look);
    assert!(come(&mut w) > 10);
    let eyes = w.game.player_body().unwrap().eyes();
    let ahead = |at: &DVec3| in_cone(*at + DVec3::Y - eyes, look, 140.0);
    assert!(!places(&w, "strata:zombie").iter().any(ahead));

    let mut w = land(|_| {});
    w.game.set_look(look);
    for y in 64..69 {
        for x in -90..=100 {
            let stone = block(&w.content, "strata:stone");
            w.loader.set_block(BlockPos::new(x, y, 0), stone);
        }
    }
    come(&mut w);
    let hidden = places(&w, "strata:zombie");
    assert!(hidden.iter().any(ahead), "behind the wall");
}

#[test]
fn the_player_is_left_in_peace_while_arriving_asleep_dead_or_watching() {
    let calm = |edit: &dyn Fn(&mut World)| {
        let mut w = land(|_| {});
        edit(&mut w);
        w.game.spawning_tick(&mut w.loader);
        for tick in 0..100 {
            w.game.tick = tick;
            w.game.spawning_tick(&mut w.loader);
        }
        places(&w, "strata:zombie").len()
    };
    let player = |w: &World| w.game.player;
    assert!(calm(&|_| {}) > 10);
    assert_eq!(calm(&|w| w.game.arriving = true), 0);
    assert_eq!(calm(&|w| w.game.settled_from = 1000), 0);
    assert_eq!(calm(&|w| assert!(w.game.set_mode(GameMode::Spectator))), 0);
    assert_eq!(
        calm(&|w| {
            let player = player(w);
            let control = w.game.ecs.controls.get_mut(player).unwrap();
            control.sleeping = Some((BlockPos::new(8, 64, 8), 0));
        }),
        0
    );
    // The camp and the spawn point stay clear, wherever the player is.
    let mut w = land(|_| {});
    let wake = DVec3::new(48.5, 64.0, 8.5);
    w.game.set_spawn(wake);
    w.game.set_creature_limit(200);
    come(&mut w);
    let nearest = (places(&w, "strata:zombie").iter())
        .map(|at| at.distance(wake))
        .fold(f64::MAX, f64::min);
    assert!(nearest >= 24.0, "{nearest}");
}

#[test]
fn options_and_the_setting_limit_them() {
    let after = |edit: &dyn Fn(&mut World)| {
        let mut w = land(|_| {});
        edit(&mut w);
        wait(&mut w, 600);
        places(&w, "strata:zombie").len()
    };
    assert_eq!(after(&|_| {}), 50, "the limit of the pack");
    assert_eq!(after(&|w| w.game.set_creature_limit(40)), 20, "its share");
    assert_eq!(after(&|w| w.game.set_creature_limit(0)), 0);
    assert_eq!(after(&|w| w.game.set_monsters(false)), 0);
    assert_eq!(after(&|w| w.game.set_creature_spawning(false)), 0);

    // Without monsters, animals still come.
    let mut w = land(|content| {
        for (_, category) in &mut content.spawning.categories {
            category.every = 0.05;
        }
    });
    w.game.set_monsters(false);
    w.game.daylight = 1.0;
    wait(&mut w, 400);
    let cows = places(&w, "strata:cow").len();
    assert!(
        (6..=8).contains(&cows),
        "up to `refill`, never alone: {cows}"
    );
    assert!(places(&w, "strata:zombie").is_empty());
}

#[test]
fn heavier_rules_are_drawn_more_often() {
    let drawn = |seed| {
        let mut w = land(rivals);
        let terra = DimensionId("strata:terra".parse().unwrap());
        w.game.set_world_seed(seed, &terra);
        wait(&mut w, 150);
        ["strata:cow", "strata:zombie"].map(|name| places(&w, name).len())
    };
    let all: Vec<[usize; 2]> = (0..8).map(drawn).collect();
    let [cows, zombies] = [0, 1].map(|kind| all.iter().map(|two| two[kind]).sum::<usize>());
    let ratio = cows as f64 / zombies as f64;
    assert!((2.4..3.7).contains(&ratio), "three to one: {ratio}");
}

/// Cows three times as many as zombies, in everything else alike.
fn rivals(content: &mut Content) {
    let zombie = rule_of(content, "strata:zombie").clone();
    let cow = rule_of(content, "strata:cow");
    let kind = cow.kind;
    *cow = SpawnRule { kind, ..zombie };
    cow.def.weight = 30;
    let all = content.spawning.categories.iter_mut();
    all.for_each(|(_, category)| category.limit = 1000);
}

fn mark(w: &mut World, mob: Entity, name: &str) {
    let mob = w.game.ecs.mobs.get_mut(mob).unwrap();
    let value = SavedValue::Text("Viator".into());
    mob.data.0.insert(name.parse().unwrap(), value);
}

#[test]
fn those_left_behind_vanish_unless_someone_cares() {
    let mut w = land(|_| {});
    w.game.set_creature_limit(0);
    let zombie = |w: &mut World, x: f64| spawn(w, "strata:zombie", [x, 64.0, -7.5]);
    let near = zombie(&mut w, 40.5);
    let left = [58.5, 60.5, 62.5, 64.5].map(|x| zombie(&mut w, x));
    let kept = ["strata:name", "strata:owner", "strata:persistent"];
    let kept = kept.map(|name| {
        let mob = zombie(&mut w, 90.5);
        mark(&mut w, mob, name);
        mob
    });
    let cow = spawn(&mut w, "strata:cow", [80.5, 64.0, 8.5]);
    let there = |w: &World, mob: Entity| w.game.ecs.mobs.get(mob).is_some();
    wait(&mut w, 40);
    assert!(left.iter().any(|&mob| there(&w, mob)), "not at once");
    wait(&mut w, 20 * 400);
    assert!(there(&w, near) && there(&w, cow));
    assert!(kept.iter().all(|&mob| there(&w, mob)));
    assert!(!left.iter().any(|&mob| there(&w, mob)));

    // Past `beyond`, at once: the player went up.
    super::vitals_tests::place_body(&mut w, DVec3::new(8.5, 200.0, 8.5));
    w.game.set_mode(GameMode::Creative);
    wait(&mut w, 21);
    assert!(!there(&w, near));
    assert!(there(&w, cow) && kept.iter().all(|&mob| there(&w, mob)));
}

#[test]
fn a_column_that_goes_takes_only_those_who_stay() {
    let mut w = land(|_| {});
    w.game.set_creature_limit(0);
    let at = [40.5, 64.0, 8.5];
    spawn(&mut w, "strata:zombie", at);
    let named = spawn(&mut w, "strata:zombie", at);
    mark(&mut w, named, "strata:name");
    spawn(&mut w, "strata:cow", at);
    wait(&mut w, 1);
    let away = crate::loader::Viewer {
        x: 8000.0,
        z: 0.0,
        yaw: 0.0,
        view_distance: 2,
    };
    w.loader.update(&away);
    wait(&mut w, 1);
    assert_eq!(w.game.ecs.mobs.iter().count(), 0);
    let grass = block(&w.content, "strata:grass_block");
    w.loader.insert(flat(ColumnPos { x: 2, z: 0 }, grass));
    wait(&mut w, 1);
    assert_eq!(places(&w, "strata:cow").len(), 1);
    assert_eq!(places(&w, "strata:zombie").len(), 1, "the named one");
}

/// New land where each column has its herd.
fn new_land(seed: u64, edit: impl FnOnce(&mut Content)) -> World {
    let mut w = land(|content| {
        let all = content.spawning.categories.iter_mut();
        all.filter(|(_, category)| !category.monsters)
            .for_each(|(_, category)| category.settles = 0.1);
        edit(content);
    });
    let terra = DimensionId("strata:terra".parse().unwrap());
    w.game.set_world_seed(seed, &terra);
    w
}

#[test]
fn new_land_gets_herds_that_hold_together_even_at_night() {
    let mut w = new_land(SEED, |content| {
        for (_, category) in &mut content.spawning.categories {
            category.every = 0.0;
        }
    });
    let mut herds = 0;
    let mut known: Vec<Entity> = Vec::new();
    for _ in 0..100 {
        wait(&mut w, 1);
        let new: Vec<Entity> = (w.game.ecs.mobs.iter())
            .map(|(entity, _)| entity)
            .filter(|entity| !known.contains(entity))
            .collect();
        known.extend(&new);
        let at: Vec<DVec3> = new.iter().map(|&mob| body(&w, mob).position).collect();
        for a in &at {
            // Several herds may come in the same tick: each cow has two others near.
            let near = at.iter().filter(|b| a.distance(**b) < 24.0).count();
            assert!(near >= 3, "a cow alone at {a}");
            assert!(a.distance(DVec3::new(8.5, 64.0, 8.5)) >= 24.0);
        }
        herds += usize::from(!new.is_empty());
    }
    let cows = places(&w, "strata:cow").len();
    assert!(herds > 1 && (20..=50).contains(&cows), "{herds} {cows}");
    wait(&mut w, 400);
    assert_eq!(places(&w, "strata:cow").len(), cows, "once and for all");
    let boxes: Vec<_> = known.iter().map(|&mob| body(&w, mob).aabb()).collect();
    let overlap = |i: usize| boxes[..i].iter().any(|other| other.overlaps(&boxes[i]));
    assert!(!(0..boxes.len()).any(overlap), "nobody inside another");
}

#[test]
fn land_someone_changed_and_a_world_without_creatures_stay_empty() {
    let mut w = new_land(SEED, |_| {});
    layer(&mut w, 62, "strata:stone");
    wait(&mut w, 100);
    assert!(places(&w, "strata:cow").is_empty());

    let mut w = new_land(SEED, |_| {});
    w.game.set_creature_spawning(false);
    wait(&mut w, 150);
    assert!(places(&w, "strata:cow").is_empty());
    // Allowed later, they come: the land was not marked.
    w.game.set_creature_spawning(true);
    wait(&mut w, 150);
    assert!(places(&w, "strata:cow").len() > 10);
}

#[test]
fn the_same_seed_brings_the_same_creatures() {
    let run = |seed| {
        let mut w = new_land(seed, |_| {});
        wait(&mut w, 150);
        let all = w.game.ecs.mobs.iter();
        all.map(|(mob, state)| (state.kind, state.yaw.to_bits(), body(&w, mob).position))
            .collect::<Vec<_>>()
    };
    let first = run(SEED);
    assert!(first.len() > 30);
    assert_eq!(first, run(SEED));
    assert_ne!(first, run(SEED + 1));
}
