//! Concrete powder sets when water touches it, wherever it comes from.

#![allow(clippy::unwrap_used)]

use super::tests::{GROUND, Plane, at, id, settle, updates};
use super::*;

#[test]
fn powder_sets_beside_flowing_water_only() {
    let mut world = Plane::new();
    let mut sim = updates();
    let powder = id("strata:red_concrete_powder");
    for x in [3, 20] {
        sim.set_block(&mut world, at(x, GROUND, 0), powder, &mut Vec::new());
    }
    settle(&mut sim, &mut world, 200);
    assert_eq!(world.block(at(3, GROUND, 0)), Some(powder), "dry");
    let water = id("strata:water");
    sim.set_block(&mut world, at(0, GROUND, 0), water, &mut Vec::new());
    settle(&mut sim, &mut world, 2000);
    let concrete = Some(id("strata:red_concrete"));
    assert_eq!(world.block(at(3, GROUND, 0)), concrete);
    assert_eq!(world.block(at(20, GROUND, 0)), Some(powder), "too far");
}

#[test]
fn powder_laid_in_water_sets_and_lava_does_nothing() {
    for (liquid, sets) in [("strata:water", true), ("strata:lava", false)] {
        let mut world = Plane::new();
        world.put(at(1, GROUND, 0), id(liquid));
        let mut sim = updates();
        let powder = id("strata:blue_concrete_powder");
        sim.set_block(&mut world, at(0, GROUND, 0), powder, &mut Vec::new());
        settle(&mut sim, &mut world, 500);
        let set = world.block(at(0, GROUND, 0)) == Some(id("strata:blue_concrete"));
        assert_eq!(set, sets, "{liquid}");
    }
}

/// A one-block puddle disappears under the powder that sets in it.
#[test]
fn powder_sets_in_the_puddle_it_replaces() {
    let powder = id("strata:red_concrete_powder");
    for (liquid, sets) in [("strata:water", true), ("strata:lava", false)] {
        for falls in [false, true] {
            let mut world = Plane::new();
            let puddle = at(0, GROUND, 0);
            for side in Face::ALL.into_iter().filter(|side| *side != Face::Up) {
                world.put(puddle.neighbour(side), id("strata:stone"));
            }
            world.put(puddle, id(liquid));
            let mut sim = updates();
            let from = if falls { at(0, GROUND + 4, 0) } else { puddle };
            sim.set_block(&mut world, from, powder, &mut Vec::new());
            sim.tick(&mut world, &mut Vec::new());
            let expected = if sets {
                "strata:red_concrete"
            } else {
                "strata:red_concrete_powder"
            };
            assert_eq!(
                world.block(puddle),
                Some(id(expected)),
                "{liquid}, falls: {falls}"
            );
        }
    }
}
