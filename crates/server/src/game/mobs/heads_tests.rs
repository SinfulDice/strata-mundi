//! Who leaves a head, how it is laid, kept and given back, and what wearing it changes.

use crate::ecs::{Entity, Sunburn};
use crate::game::advancement_tests::{all_but, made};
use crate::game::combat_tests::strike;
use crate::game::mind_tests::{minded, thoughts};
use crate::game::mob_tests::{field, fill, spawn};
use crate::game::storage_tests::{item, put, survival};
use crate::game::tests::{World, block, mine_side, place, wait};
use crate::game::vitals_tests::place_body;
use crate::game::*;
use strata_core::blast::Blast;
use strata_core::content::{Face, HeadState};
use strata_core::inventory::{ARMOR, LOOKS};

const PLACE: [f64; 3] = [8.5, 64.0, 8.5];

fn chance(w: &World, name: &str) -> f64 {
    let kind = w.content.entities.key(&name.parse().unwrap()).unwrap();
    w.content.heads.of_species(kind).unwrap().chance
}

/// How many heads of `species` lie around.
fn heads(w: &World, species: &str) -> u32 {
    let head = item(w, &format!("{species}_head"));
    let lying = w.game.ecs.drops.iter().map(|(_, drop)| &drop.stack);
    (lying.filter(|stack| stack.item == head))
        .map(|stack| u32::from(stack.count))
        .sum()
}

/// The heads of `count` of `species` dying each at another tick, once `edit`ed.
fn of_many(species: &str, count: u64, edit: impl Fn(&mut World, Entity)) -> usize {
    let mut w = field();
    let mob = spawn(&mut w, species, PLACE);
    edit(&mut w, mob);
    (0..count)
        .filter(|_| {
            w.game.tick += 1;
            w.game.severed_head(mob).is_some()
        })
        .count()
}

#[test]
fn a_grown_wild_creature_rarely_leaves_its_head_however_it_dies() {
    for species in ["strata:cow", "strata:zombie", "strata:trout"] {
        let heads = of_many(species, 5_000, |_, _| {});
        assert!((60..=145).contains(&heads), "{species}: {heads}");
    }
}

#[test]
fn neither_the_young_nor_the_tamed_nor_the_sunburnt_leave_one() {
    let young = of_many("strata:cow", 2_000, |w, cow| {
        w.game.ecs.mobs.get_mut(cow).unwrap().rearing.grown_at = Some(u32::MAX);
    });
    let tamed = of_many("strata:dog", 2_000, |w, dog| {
        w.game.ecs.mobs.get_mut(dog).unwrap().rearing.tame = true;
    });
    let mut w = field();
    let zombie = spawn(&mut w, "strata:zombie", PLACE);
    w.game.ecs.mobs.get_mut(zombie).unwrap().sun = Some(Sunburn {
        tick: w.game.tick,
        on_built: false,
        fatal: true,
    });
    assert_eq!((young, tamed, w.game.head_chance(zombie)), (0, 0, 0.0));
}

/// A zombie held in front of the player, struck to death with `weapon`; the chance it had
/// to leave its head.
fn finished_with(weapon: &str, blows: u32) -> f64 {
    let mut w = survival();
    put(&mut w, 0, weapon, 1);
    let zombie = spawn(&mut w, "strata:zombie", [8.5, 64.0, 7.0]);
    w.game.thinking = false;
    for _ in 1..blows {
        strike(&mut w, zombie);
        wait(&mut w, 30);
        set_health_of(&mut w, zombie, 20.0);
    }
    w.game.aim_at_neck(zombie, 0.0);
    w.game.ecs.mobs.get_mut(zombie).unwrap().struck = None;
    set_health_of(&mut w, zombie, 500.0);
    strike(&mut w, zombie);
    w.game.head_chance(zombie)
}

fn set_health_of(w: &mut World, mob: Entity, health: f32) {
    let healths = w.game.ecs.healths.get_mut(mob).unwrap();
    healths.max = healths.max.max(health);
    healths.current = health;
}

#[test]
fn the_executioner_s_axe_adds_to_the_chance_of_the_last_blow_only() {
    let w = field();
    let base = chance(&w, "strata:zombie");
    assert!((finished_with("strata:iron_sword", 1) - base).abs() < 1e-9);
    let axe = finished_with("strata:executioner_axe", 1);
    assert!((axe - base - 0.10).abs() < 1e-6, "{axe}");

    let mut w = survival();
    put(&mut w, 0, "strata:executioner_axe", 1);
    let zombie = spawn(&mut w, "strata:zombie", [8.5, 64.0, 7.0]);
    w.game.thinking = false;
    strike(&mut w, zombie);
    w.game.tick += 1;
    let later = w.game.head_chance(zombie);
    assert!((later - base).abs() < 1e-9, "it died of something else");
}

#[test]
fn a_head_falls_with_the_rest_of_what_it_leaves() {
    let mut w = survival();
    w.game.thinking = false;
    put(&mut w, 0, "strata:executioner_axe", 1);
    let mut left = 0;
    for _ in 0..100 {
        let chicken = spawn(&mut w, "strata:chicken", [8.5, 64.0, 7.0]);
        wait(&mut w, 30);
        strike(&mut w, chicken);
        assert!(w.game.ecs.mobs.get(chicken).is_none(), "one blow is enough");
        left += heads(&w, "strata:chicken");
        let drops: Vec<Entity> = w.game.ecs.drops.iter().map(|(drop, _)| drop).collect();
        drops.into_iter().for_each(|drop| w.game.remove_drop(drop));
    }
    assert!((4..=24).contains(&left), "{left} in a hundred");
}

#[test]
fn a_head_turns_toward_who_lays_it_and_hangs_on_walls() {
    let mut w = survival();
    let head = block(&w.content, "strata:wolf_head");
    let floor = BlockPos::new(8, 63, 6);
    assert!(!place(&mut w, floor, Face::Up, head).is_empty());
    let state = |w: &World, at: BlockPos| {
        let form = w
            .content
            .blocks
            .get(w.loader.block(at).unwrap())
            .unwrap()
            .form;
        form.and_then(|form| form.head())
    };
    // The player looks north: the head looks back at them.
    assert_eq!(
        state(&w, floor.neighbour(Face::Up)),
        Some(HeadState::Floor(8))
    );
    fill(&mut w, [6, 64, 5], [6, 65, 5], "strata:stone");
    wait(&mut w, 10);
    let wall = BlockPos::new(6, 65, 5);
    assert!(!place(&mut w, wall, Face::South, head).is_empty());
    let hung = wall.neighbour(Face::South);
    assert_eq!(state(&w, hung), Some(HeadState::Wall(Face::North)));
}

#[test]
fn a_head_comes_back_once_when_broken_or_when_its_support_goes() {
    for (support, face) in [
        (BlockPos::new(8, 63, 6), Face::Up),
        (BlockPos::new(6, 65, 5), Face::South),
    ] {
        for broken in [true, false] {
            let mut w = survival();
            fill(&mut w, [6, 64, 5], [6, 65, 5], "strata:stone");
            let head = block(&w.content, "strata:wolf_head");
            assert!(!place(&mut w, support, face, head).is_empty());
            let at = support.neighbour(face);
            wait(&mut w, 10);
            if broken {
                mine_side(&mut w, at, face);
            } else {
                w.game.set_mode(GameMode::Creative);
                assert!(!w.game.break_block(&mut w.loader, support).is_empty());
            }
            wait(&mut w, 5);
            assert_eq!(w.loader.block(at), Some(BlockId::AIR));
            let held = w.game.inventory().slots.count(item(&w, "strata:wolf_head"));
            assert_eq!(heads(&w, "strata:wolf") + held, 1, "{face:?} {broken}");
        }
    }
}

#[test]
fn an_explosion_gives_the_heads_back() {
    let mut w = field();
    w.game.set_mode(GameMode::Survival);
    place_body(&mut w, glam::DVec3::new(-14.5, 64.0, -14.5));
    fill(&mut w, [8, 64, 9], [8, 64, 9], "strata:zombie_head__turn_3");
    fill(&mut w, [10, 64, 8], [10, 65, 8], "strata:oak_planks");
    fill(
        &mut w,
        [9, 65, 8],
        [9, 65, 8],
        "strata:zombie_head__east_wall",
    );
    let blast = Blast {
        power: 5.0,
        reach: 6.0,
        damage: 12.0,
        push: 1.0,
    };
    let at = glam::DVec3::new(8.5, 64.5, 8.5);
    let mut changes = Vec::new();
    w.game
        .explode(&mut w.loader, (&blast, at, None), &mut changes);
    wait(&mut w, 5);
    assert_eq!(heads(&w, "strata:zombie"), 2);
}

#[test]
fn heads_do_not_make_a_home() {
    let w = field();
    let refuge = &w.content.spawning.refuge;
    for head in w.content.heads.iter() {
        assert_eq!(refuge.sign(head.block).weight, 0.0, "{}", head.name);
    }
}

/// Whether a zombie 14 blocks away sees the player, who wears `head` in `slot`.
fn seen_wearing(slot: Option<usize>, head: &str) -> bool {
    let mut w = minded([8.5, 64.0, -5.5]);
    if let Some(slot) = slot {
        put(&mut w, slot, head, 1);
    }
    let zombie = spawn(&mut w, "strata:zombie", PLACE);
    let sight = {
        let kind = w.game.ecs.mobs.get(zombie).unwrap().kind;
        w.game
            .rules
            .entity(kind)
            .unwrap()
            .mind
            .as_ref()
            .unwrap()
            .senses
            .sight
    };
    assert!(sight > 14.0 && sight * 0.5 < 14.0, "{sight}");
    wait(&mut w, 8);
    (thoughts(&w, zombie).of(w.game.player)).is_some_and(|known| known.visible)
}

#[test]
fn the_head_of_its_kind_hides_from_it_in_the_slot_of_the_helmet_alone() {
    assert!(seen_wearing(None, ""));
    assert!(!seen_wearing(Some(ARMOR.start), "strata:zombie_head"));
    assert!(seen_wearing(Some(ARMOR.start), "strata:skeleton_head"));
    assert!(
        seen_wearing(Some(LOOKS.start), "strata:zombie_head"),
        "only shown"
    );
}

#[test]
fn a_head_changes_no_statistic() {
    let mut w = survival();
    let bare = w.game.equipment();
    put(&mut w, ARMOR.start, "strata:zombie_head", 1);
    assert_eq!(w.game.equipment(), bare);
}

#[test]
fn the_collection_keeps_what_was_found_and_makes_its_advancements() {
    let mut w = survival();
    let gallery = ["strata:gallery", "strata:all_heads"];
    all_but(&mut w, &gallery);
    let names: Vec<String> = w
        .content
        .heads
        .iter()
        .map(|head| head.name.to_string())
        .collect();
    for (index, name) in names.iter().enumerate() {
        put(&mut w, 0, name, 1);
        w.game.inventory_progress();
        assert_eq!(made(&w, gallery[0]), index + 1 >= 10);
        assert_eq!(made(&w, gallery[1]), index + 1 == names.len());
    }
    let saved = w.game.saved_progress();
    assert_eq!(saved.heads.len(), names.len());
    let text = ron::to_string(&saved).unwrap();
    let mut again = survival();
    again.game.restore_progress(ron::from_str(&text).unwrap());
    assert_eq!(again.game.saved_progress().heads, saved.heads);
}

#[test]
fn a_pack_with_one_more_species_asks_for_one_more_head() {
    let mut w = survival();
    all_but(&mut w, &["strata:all_heads"]);
    let mut saved = w.game.saved_progress();
    let names = w.content.heads.iter().map(|head| head.name.clone());
    saved.heads = names.skip(1).collect();
    w.game.restore_progress(saved);
    assert!(!made(&w, "strata:all_heads"));
}

#[test]
fn creative_finds_nothing() {
    let mut w = survival();
    w.game.set_mode(GameMode::Creative);
    put(&mut w, 0, "strata:cow_head", 1);
    w.game.inventory_progress();
    assert!(w.game.saved_progress().heads.is_empty());
}

#[test]
fn an_arrow_does_not_cut_like_the_axe_that_wounded() {
    let mut w = survival();
    w.game.thinking = false;
    put(&mut w, 0, "strata:executioner_axe", 1);
    let zombie = spawn(&mut w, "strata:zombie", [8.5, 64.0, 7.0]);
    set_health_of(&mut w, zombie, 500.0);
    strike(&mut w, zombie);
    let base = chance(&w, "strata:zombie");
    assert!(w.game.head_chance(zombie) > base);
    wait(&mut w, 20);
    w.game.land_blow(crate::game::minds::Blow {
        target: zombie,
        by: w.game.player,
        from: DVec3::from(PLACE),
        kind: &strata_core::survival::engine("arrow"),
        damage: 2.0,
        push: 0.0,
    });
    assert_eq!(
        w.game.ecs.mobs.get(zombie).unwrap().struck,
        Some(w.game.tick)
    );
    assert!((w.game.head_chance(zombie) - base).abs() < 1e-9);
}

#[test]
fn a_head_that_goes_straight_into_a_bag_is_found_too() {
    let mut w = survival();
    put(&mut w, 0, "strata:leather_backpack", 1);
    let head = item(&w, "strata:cow_head");
    let head = strata_core::inventory::ItemStack::new(head, 1, &w.game.rules);
    let inventory = w.game.ecs.inventories.get_mut(w.game.player).unwrap();
    let bag = inventory.slots.slots[0].as_mut().unwrap();
    let layout = w.game.rules.bags.get(bag.item).unwrap().layout.clone();
    let mut inside = strata_core::bag::BagContents::read(&bag.data, &layout).0;
    inside.storage.slots[0] = Some(head);
    inside.write(&mut bag.data);
    w.game.inventory_progress();
    assert_eq!(w.game.saved_progress().heads.len(), 1);
}

#[test]
fn a_head_in_the_other_hand_is_not_worn() {
    let mut w = survival();
    put(
        &mut w,
        strata_core::inventory::OFFHAND,
        "strata:wolf_head",
        1,
    );
    assert!(w.game.worn_items().is_empty());
    put(&mut w, ARMOR.start, "strata:wolf_head", 1);
    assert_eq!(w.game.worn_items().len(), 1);
}
