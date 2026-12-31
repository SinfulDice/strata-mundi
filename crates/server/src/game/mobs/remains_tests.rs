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

#[test]
fn a_zombie_leaves_rags_and_seldom_metal() {
    let left = hundred("strata:zombie");
    assert_eq!(left.len(), 2, "{left:?}");
    assert!((30..70).contains(&left["strata:cloth"]), "{left:?}");
    assert!((3..25).contains(&left["strata:iron_nugget"]), "{left:?}");
}

#[test]
fn a_skeleton_leaves_arrows_and_feathers() {
    let left = hundred("strata:skeleton");
    assert_eq!(left.len(), 2, "{left:?}");
    assert!((70..130).contains(&left["strata:arrow"]), "{left:?}");
    assert!((30..70).contains(&left["strata:feather"]), "{left:?}");
}
