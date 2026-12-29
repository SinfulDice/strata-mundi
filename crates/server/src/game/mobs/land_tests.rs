//! What creatures leave, warn of and graze, the grass that comes back, and what the save
//! keeps of how they were raised.

use super::raise_tests::{color, dropped, farm, give, ranch, rearing, tend};
use crate::ecs::{Entity, Rearing};
use crate::game::mind_tests::{give_mind, thoughts};
use crate::game::mob_tests::{body, field, field_with, fill, spawn, state};
use crate::game::tests::{World, wait};
use strata_core::companion::Order;
use strata_core::content::Content;
use strata_core::coords::{BlockPos, ColumnPos};
use strata_core::survival::{EffectGrant, engine};

fn kill(w: &mut World, mob: Entity) {
    w.game.ecs.healths.get_mut(mob).unwrap().current = 0.0;
    wait(w, 1);
    assert!(w.game.ecs.mobs.get(mob).is_none());
}

fn total(w: &World, names: &[&str]) -> u16 {
    names.iter().map(|name| dropped(w, name)).sum()
}

#[test]
fn a_dead_cow_leaves_meat_and_leather_but_a_calf_nothing() {
    let mut w = farm();
    let cow = spawn(&mut w, "strata:cow", [2.5, 64.0, 14.5]);
    kill(&mut w, cow);
    let (meat, leather) = (dropped(&w, "strata:beef"), dropped(&w, "strata:leather"));
    assert!((1..=3).contains(&meat) && (1..=2).contains(&leather));
    let calf = spawn(&mut w, "strata:cow", [2.5, 64.0, 14.5]);
    w.game.make_young(calf);
    let drops = w.game.ecs.drops.len();
    kill(&mut w, calf);
    assert_eq!(w.game.ecs.drops.len(), drops);
}

#[test]
fn burning_meat_is_cooked() {
    let mut w = farm();
    let pig = spawn(&mut w, "strata:pig", [2.5, 64.0, 14.5]);
    let fire = (w.game.rules.survival.effects.iter())
        .find(|(_, def)| def.ends_in_water)
        .map(|(id, _)| id.clone())
        .unwrap();
    let burns = EffectGrant {
        effect: fire,
        seconds: 10.0,
        strength: 1.0,
    };
    w.game.ecs.effects.get_mut(pig).unwrap().give(&burns);
    kill(&mut w, pig);
    assert_eq!(dropped(&w, "strata:porkchop"), 0);
    assert!((1..=3).contains(&dropped(&w, "strata:cooked_porkchop")));
}

#[test]
fn a_sheep_leaves_its_wool_unless_shorn() {
    for shorn in [false, true] {
        let mut w = farm();
        let sheep = spawn(&mut w, "strata:sheep", [2.5, 64.0, 14.5]);
        let green = color(&w, "strata:green");
        let rearing = &mut w.game.ecs.mobs.get_mut(sheep).unwrap().rearing;
        (rearing.coat, rearing.shorn) = (green, shorn);
        kill(&mut w, sheep);
        assert_eq!(dropped(&w, "strata:green_wool"), u16::from(!shorn));
        assert!(total(&w, &["strata:mutton"]) > 0);
    }
}

fn grazing(content: &mut Content) {
    let eat = r#"(does: Eat(blocks: {"strata:grass_block": "strata:dirt"}, lasts: 1),
        weight: 5, pause: (100, 100))"#;
    give_mind(content, "strata:sheep", &[eat]);
}

#[test]
fn grazing_gives_the_wool_back_even_where_the_land_stays_whole() {
    for allowed in [true, false] {
        let mut w = ranch(field_with(grazing));
        w.game.set_creatures_change_blocks(allowed);
        fill(&mut w, [0, 63, 0], [15, 63, 15], "strata:grass_block");
        let sheep = spawn(&mut w, "strata:sheep", [8.5, 64.0, 8.5]);
        w.game.ecs.mobs.get_mut(sheep).unwrap().rearing.shorn = true;
        wait(&mut w, 60);
        assert!(!rearing(&w, sheep).shorn, "{allowed}");
        assert_eq!(count(&w, "strata:dirt"), usize::from(allowed));
    }
}

/// How many of the blocks of the ground of the middle column are `name`.
fn count(w: &World, name: &str) -> usize {
    let block = w.content.blocks.key(&name.parse().unwrap()).unwrap();
    (0..16)
        .flat_map(|x| (0..16).map(move |z| BlockPos::new(x, 63, z)))
        .filter(|&pos| w.loader.block(pos) == Some(block))
        .count()
}

#[test]
fn bare_dirt_turns_green_again_beside_grass_only() {
    let mut w = field();
    fill(&mut w, [0, 63, 0], [15, 63, 15], "strata:grass_block");
    fill(&mut w, [4, 63, 4], [7, 63, 7], "strata:dirt");
    fill(&mut w, [12, 63, 12], [12, 63, 12], "strata:dirt");
    fill(&mut w, [12, 66, 12], [12, 66, 12], "strata:stone");
    fill(&mut w, [-14, 63, -14], [-12, 63, -12], "strata:dirt");
    w.game.set_creatures_change_blocks(false);
    wait(&mut w, 4000);
    assert_eq!(
        count(&w, "strata:dirt"),
        17,
        "not where the land is left alone"
    );
    w.game.set_creatures_change_blocks(true);
    wait(&mut w, 48_000);
    assert_eq!(count(&w, "strata:dirt"), 1, "all but the one under a roof");
    let dirt = w.content.blocks.key(&"strata:dirt".parse().unwrap());
    assert_eq!(
        w.loader.block(BlockPos::new(-13, 63, -13)),
        dirt,
        "no grass there"
    );
}

#[test]
fn fear_goes_through_the_flock() {
    let flee = r#"(does: Flee(whom: [Fears], distance: 14), weight: 80)"#;
    for alone in [false, true] {
        let mut w = ranch(field_with(|content| {
            give_mind(
                content,
                "strata:sheep",
                &[flee, "(does: Rest(lasts: (9, 9)), weight: 1)"],
            );
            let zombie = content.entities.key(&"strata:zombie".parse().unwrap());
            let sheep = content.entities.key(&"strata:sheep".parse().unwrap());
            for (_, id, entity) in content.entities.iter_mut() {
                if id.to_string() == "strata:sheep" {
                    let mut mind = (**entity.mind.as_ref().unwrap()).clone();
                    mind.rally = 12.0;
                    let bonds = |kind| mind.others.get(&kind).copied().unwrap_or_default();
                    let (mut fear, mut kin) = (bonds(zombie.unwrap()), bonds(sheep.unwrap()));
                    (fear.fear, fear.kin, kin.kin) = (true, false, true);
                    mind.others.insert(zombie.unwrap(), fear);
                    mind.others.insert(sheep.unwrap(), kin);
                    entity.mind = Some(std::sync::Arc::new(mind));
                }
            }
        }));
        // It looks north, its back to the zombie, ten blocks away: too far to run by itself.
        let far = spawn(&mut w, "strata:sheep", [8.5, 64.0, 4.5]);
        if !alone {
            let near = spawn(&mut w, "strata:sheep", [8.5, 64.0, 10.5]);
            w.game.ecs.mobs.get_mut(near).unwrap().yaw = std::f32::consts::PI;
        }
        wait(&mut w, 25);
        let zombie = spawn(&mut w, "strata:zombie", [8.5, 64.0, 14.5]);
        let kept = |w: &mut World| w.game.order_mob(zombie, true);
        kept(&mut w);
        wait(&mut w, 60);
        let moved = 4.5 - body(&w, far).position.z;
        assert_eq!(
            moved > 1.0,
            !alone,
            "{moved} {:?}",
            thoughts(&w, far).alarmed_until
        );
    }
}

fn reloaded(w: &mut World) -> Entity {
    let saved = w.game.saved_mobs();
    assert_eq!(saved.len(), 1);
    let bytes = postcard::to_stdvec(&saved[0].1).unwrap();
    let only = w.game.ecs.mobs.iter().next().unwrap().0;
    w.game.remove_mob(only);
    let pos: ColumnPos = saved[0].0;
    w.loader
        .mobs
        .put(pos, postcard::from_bytes(&bytes).unwrap());
    let World { game, loader, .. } = w;
    game.wake_column_mobs(loader, pos);
    w.game.ecs.mobs.iter().next().unwrap().0
}

#[test]
fn the_save_keeps_how_it_was_raised() {
    let mut w = farm();
    let sheep = spawn(&mut w, "strata:sheep", [8.5, 64.0, 6.5]);
    let raised = Rearing {
        rests_until: 5000,
        loves_until: 900,
        milked_until: 700,
        coat: color(&w, "strata:purple"),
        shorn: true,
        ..Rearing::default()
    };
    w.game.ecs.mobs.get_mut(sheep).unwrap().rearing = raised;
    w.game.ecs.mobs.get_mut(sheep).unwrap().age = 100;
    let back = reloaded(&mut w);
    assert_eq!(rearing(&w, back), raised);
    assert_eq!(state(&w, back).age, 100);

    w.game.make_young(back);
    let scale = state(&w, back).scale;
    let back = reloaded(&mut w);
    assert_eq!(rearing(&w, back).grown_at, Some(100 + 24_000));
    assert_eq!(state(&w, back).scale, scale);
    give(&mut w, "strata:shears", 1);
    assert!(!tend(&mut w, back), "not shorn twice");
}

#[test]
fn a_cow_milked_and_at_rest_still_is_after_a_reload() {
    let mut w = farm();
    let cow = spawn(&mut w, "strata:cow", [8.5, 64.0, 6.5]);
    let used = ["strata:bucket", "strata:fern"];
    let ready = |w: &mut World, cow, ready: bool| {
        for name in used {
            give(w, name, 1);
            assert_eq!(tend(w, cow), ready, "{name}");
        }
    };
    ready(&mut w, cow, true);
    let rests = state(&w, cow).age + 6000;
    let mob = w.game.ecs.mobs.get_mut(cow).unwrap();
    (mob.rearing.loves_until, mob.rearing.rests_until) = (0, rests);
    let back = reloaded(&mut w);
    ready(&mut w, back, false);
    w.game.ecs.mobs.get_mut(back).unwrap().age = rests;
    ready(&mut w, back, true);
}

#[test]
fn a_colour_whose_pack_is_gone_is_kept_for_its_return() {
    let mut w = farm();
    let sheep = spawn(&mut w, "strata:sheep", [8.5, 64.0, 6.5]);
    let dye = crate::save::SavedValue::Id("other:ultraviolet".parse().unwrap());
    let mob = w.game.ecs.mobs.get_mut(sheep).unwrap();
    mob.data.0.insert(engine("coat"), dye.clone());
    mob.rearing.coat = None;
    let back = reloaded(&mut w);
    assert_eq!(rearing(&w, back).coat, None);
    let saved = w.game.saved_mobs();
    assert_eq!(saved[0].1.data.0.get(&engine("coat")), Some(&dye));
}

#[test]
fn an_owner_an_order_hunger_and_an_egg_to_come_are_saved() {
    let mut w = farm();
    let wolf = spawn(&mut w, "strata:wolf", [8.5, 64.0, 6.5]);
    w.game.give_owner(wolf);
    w.game.sate(wolf);
    let mob = w.game.ecs.mobs.get_mut(wolf).unwrap();
    (mob.rearing.order, mob.rearing.lays_at) = (Order::Stay, Some(4000));
    let sated = mob.sated_until;
    assert!(sated >= 1200 * 20);
    let back = reloaded(&mut w);
    let kept = rearing(&w, back);
    assert!(kept.tame && kept.order == Order::Stay && w.game.is_tame(back));
    assert_eq!(kept.lays_at, Some(4000));
    let mob = state(&w, back);
    assert_eq!((mob.sated_until, mob.is_kept()), (sated, true));
    w.game.ecs.mobs.get_mut(back).unwrap().rearing = Rearing {
        trust_left: Some(2),
        ..Rearing::default()
    };
    w.game.ecs.mobs.get_mut(back).unwrap().data.0.clear();
    let back = reloaded(&mut w);
    assert_eq!(rearing(&w, back).trust_left, Some(2));
    assert!(!w.game.is_tame(back));
}
