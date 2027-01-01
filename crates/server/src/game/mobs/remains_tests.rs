//! What monsters leave.

use crate::game::mob_tests::{field, spawn};
use std::collections::BTreeMap;

/// How many of each item a hundred of them leave.
fn hundred(species: &str) -> BTreeMap<String, u32> {
    let mut w = field();
    let mob = spawn(&mut w, species, [8.5, 64.0, 8.5]);
    let mut left = BTreeMap::new();
    for _ in 0..100 {
        w.game.tick += 1;
        for stack in w.game.remains_of(mob) {
            let name = w.content.items.identifier(stack.item).unwrap().to_string();
            *left.entry(name).or_default() += u32::from(stack.count);
        }
    }
    left
}

/// Between so many of each item for a hundred creatures, and nothing else.
fn check(species: &str, expected: &[(&str, std::ops::Range<u32>)]) {
    let left = hundred(species);
    assert_eq!(left.len(), expected.len(), "{species}: {left:?}");
    for (item, count) in expected {
        assert!(count.contains(&left[*item]), "{species}: {left:?}");
    }
}

#[test]
fn each_monster_leaves_its_own_things() {
    check(
        "strata:zombie",
        &[("strata:cloth", 70..130), ("strata:iron_nugget", 8..35)],
    );
    check(
        "strata:skeleton",
        &[("strata:arrow", 70..130), ("strata:feather", 30..70)],
    );
    check("strata:spider", &[("strata:rope", 130..170)]);
    check("strata:puffball", &[("strata:brown_mushroom", 70..130)]);
    check("strata:giant_bat", &[("strata:leather", 30..70)]);
    check(
        "strata:cave_prowler",
        &[("strata:coal", 170..230), ("strata:iron_nugget", 70..130)],
    );
}

#[test]
fn all_that_monsters_leave_serves_to_make_something_or_to_shoot() {
    let w = field();
    let content = &w.content;
    for (kind, id, species) in content.entities.iter() {
        if !species.mob.as_ref().is_some_and(|mob| mob.hostile) {
            continue;
        }
        let table = w.game.rules.husbandry.loot(kind).unwrap();
        let items = table.possible_items(None);
        assert!(!items.is_empty(), "{id}");
        for item in items {
            let made = (content.recipes.iter())
                .any(|(.., recipe)| recipe.ingredients().iter().any(|i| i.accepts(item)));
            let shot = content.items.get(item).unwrap().ammo.is_some();
            assert!(made || shot, "{id}: {item:?}");
        }
    }
}
