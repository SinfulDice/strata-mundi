#![allow(clippy::unwrap_used)]

use super::*;
use crate::content::Content;
use crate::pack::PackSet;
use crate::updates::{BlockChange, BlockUpdates, FluidSettings, UpdateRules};
use std::collections::HashMap;
use std::path::Path;
use std::sync::{Arc, OnceLock};

const GROUND: i32 = 64;

fn content() -> &'static Content {
    static CONTENT: OnceLock<Content> = OnceLock::new();
    CONTENT.get_or_init(|| {
        let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../assets/packs");
        let packs = PackSet::discover(&dir, &mut Vec::new());
        Content::load(&packs, &PackSet::default()).0
    })
}

fn id(name: &str) -> BlockId {
    content().blocks.key(&name.parse().unwrap()).unwrap()
}

/// Stone below y = 64, air above; what the generator made is written straight in.
#[derive(Default)]
struct Plane {
    blocks: HashMap<BlockPos, BlockId>,
}

impl BlockAccess for Plane {
    fn block(&self, pos: BlockPos) -> Option<BlockId> {
        let default = if pos.y < GROUND {
            id("strata:stone")
        } else {
            BlockId::AIR
        };
        Some(self.blocks.get(&pos).copied().unwrap_or(default))
    }

    fn set_block(&mut self, pos: BlockPos, block: BlockId) -> bool {
        self.blocks.insert(pos, block);
        true
    }
}

fn at(x: i32, y: i32, z: i32) -> BlockPos {
    BlockPos::new(x, y, z)
}

fn updates(enabled: bool) -> BlockUpdates {
    let mut updates = BlockUpdates::new(
        Arc::new(UpdateRules::new(content())),
        FluidSettings::default(),
    );
    updates.set_structure_settings(StructureSettings {
        enabled,
        ..StructureSettings::default()
    });
    updates
}

struct Site {
    world: Plane,
    sim: BlockUpdates,
    changes: Vec<BlockChange>,
}

impl Site {
    fn new(enabled: bool) -> Self {
        Self {
            world: Plane::default(),
            sim: updates(enabled),
            changes: Vec::new(),
        }
    }

    fn set(&mut self, pos: BlockPos, name: &str) {
        let block = if name == "air" {
            BlockId::AIR
        } else {
            id(name)
        };
        self.sim
            .set_block(&mut self.world, pos, block, &mut self.changes);
    }

    fn settle(&mut self) {
        for _ in 0..200 {
            if self.sim.active() == 0 {
                return;
            }
            self.sim.tick(&mut self.world, &mut self.changes);
        }
        panic!("still falling after 200 ticks");
    }

    fn is(&self, pos: BlockPos, name: &str) -> bool {
        let block = if name == "air" {
            BlockId::AIR
        } else {
            id(name)
        };
        self.world.block(pos) == Some(block)
    }

    /// Oak planks standing from the ground up to `top`, then reaching out along +x.
    fn post_and_beam(&mut self, top: i32, length: i32) {
        for y in GROUND..=top {
            self.set(at(0, y, 0), "strata:oak_planks");
        }
        for x in 1..=length {
            self.set(at(x, top, 0), "strata:oak_planks");
            self.settle();
        }
    }
}

#[test]
fn an_overhang_of_its_span_holds_one_more_falls_to_the_ground() {
    let mut site = Site::new(true);
    site.post_and_beam(68, 4);
    assert!(site.is(at(4, 68, 0), "strata:oak_planks"));
    site.set(at(5, 68, 0), "strata:oak_planks");
    site.settle();
    assert!(site.is(at(5, 68, 0), "air"));
    assert!(site.is(at(5, GROUND, 0), "strata:oak_planks"));
    assert!(site.is(at(4, 68, 0), "strata:oak_planks"));
}

#[test]
fn spans_come_from_the_pack() {
    let mut site = Site::new(true);
    for y in GROUND..=68 {
        site.set(at(0, y, 0), "strata:iron_block");
    }
    for x in 1..=12 {
        site.set(at(x, 68, 0), "strata:iron_block");
        site.settle();
    }
    assert!(site.is(at(12, 68, 0), "strata:iron_block"));
    site.set(at(13, 68, 0), "strata:iron_block");
    site.settle();
    assert!(site.is(at(13, GROUND, 0), "strata:iron_block"));
}

#[test]
fn breaking_a_pillar_drops_what_it_held() {
    let mut site = Site::new(true);
    for y in GROUND..68 {
        site.set(at(0, y, 0), "strata:oak_planks");
        site.set(at(8, y, 0), "strata:oak_planks");
    }
    for x in 0..=8 {
        site.set(at(x, 68, 0), "strata:oak_planks");
    }
    site.settle();
    assert!((0..=8).all(|x| site.is(at(x, 68, 0), "strata:oak_planks")));
    site.set(at(8, 66, 0), "air");
    site.settle();
    assert!((0..=4).all(|x| site.is(at(x, 68, 0), "strata:oak_planks")));
    assert!((5..=8).all(|x| site.is(at(x, 68, 0), "air")));
    assert!((5..=7).all(|x| site.is(at(x, GROUND, 0), "strata:oak_planks")));
    assert!(site.is(at(8, 67, 0), "strata:oak_planks"));
}

#[test]
fn nothing_falls_when_the_option_is_off() {
    let mut site = Site::new(false);
    site.post_and_beam(68, 7);
    site.set(at(2, 72, 3), "strata:sand");
    site.settle();
    assert!(site.is(at(7, 68, 0), "strata:oak_planks"));
    assert!(site.is(at(2, 72, 3), "strata:sand"));
}

#[test]
fn sand_needs_a_block_beneath() {
    let mut site = Site::new(true);
    site.post_and_beam(66, 0);
    site.set(at(1, 66, 0), "strata:sand");
    site.settle();
    assert!(site.is(at(1, GROUND, 0), "strata:sand"));
    site.set(at(0, 67, 0), "strata:sand");
    site.settle();
    assert!(site.is(at(0, 67, 0), "strata:sand"));
}

#[test]
fn blocks_without_overhang_never_fall() {
    let mut site = Site::new(true);
    site.set(at(3, 80, 3), "strata:oak_leaves");
    site.set(at(4, 80, 3), "strata:oak_planks");
    site.settle();
    assert!(site.is(at(3, 80, 3), "strata:oak_leaves"));
    assert!(site.is(at(4, 80, 3), "strata:oak_planks"));
}

#[test]
fn generated_terrain_stands_until_changed_nearby() {
    let mut site = Site::new(true);
    site.world.set_block(at(20, 90, 20), id("strata:stone"));
    site.set(at(0, GROUND, 0), "strata:dirt");
    site.settle();
    assert!(site.is(at(20, 90, 20), "strata:stone"));
    site.set(at(20, 91, 20), "strata:stone");
    site.settle();
    assert!(site.is(at(20, GROUND, 20), "strata:stone"));
    assert!(site.is(at(20, GROUND + 1, 20), "strata:stone"));
}

/// A 15 × 15 room dug four blocks high under 10 blocks of stone.
fn wide_room(site: &mut Site) {
    for (x, z) in (0..15).flat_map(|x| (0..15).map(move |z| (x, z))) {
        for y in 50..54 {
            site.world.set_block(at(x, y, z), BlockId::AIR);
        }
    }
}

#[test]
fn a_mine_too_wide_caves_in_at_its_middle() {
    let mut site = Site::new(true);
    wide_room(&mut site);
    site.set(at(0, 54, 0), "air");
    site.sim.tick(&mut site.world, &mut site.changes);
    assert!(site.is(at(7, 50, 7), "strata:stone"));
    assert!(site.is(at(7, 54, 7), "air"));
    assert!(site.is(at(5, 54, 5), "strata:stone"));
    assert!(site.is(at(1, 50, 1), "air"));
}

#[test]
fn falls_are_deterministic() {
    let run = || {
        let mut site = Site::new(true);
        wide_room(&mut site);
        site.set(at(3, 54, 9), "air");
        site.settle();
        site.changes
    };
    let first = run();
    assert!(first.len() > 20);
    assert_eq!(first, run());
}

#[test]
fn the_preview_tells_the_reach_left() {
    let mut site = Site::new(true);
    site.post_and_beam(68, 2);
    let rules = StructureRules::new(content());
    let planks = id("strata:oak_planks");
    let reach = |x| super::reach(&site.world, &rules, at(x, 68, 0), planks).unwrap();
    assert_eq!(reach(3).left(), Some(1));
    assert_eq!(reach(3).distance, Some(3));
    let resting = super::reach(&site.world, &rules, at(2, 69, 0), planks).unwrap();
    assert_eq!(resting.left(), Some(2));
    let hanging = super::reach(&site.world, &rules, at(2, 67, 0), planks).unwrap();
    assert_eq!(hanging.left(), Some(1));
    assert_eq!(reach(1).left(), Some(3));
    let on_ground = super::reach(&site.world, &rules, at(5, GROUND, 5), planks).unwrap();
    assert_eq!(on_ground.left(), Some(4));
    assert!(
        super::reach(&site.world, &rules, at(9, 70, 9), planks)
            .unwrap()
            .left()
            .is_none()
    );
    assert!(super::reach(&site.world, &rules, at(9, 70, 9), id("strata:chest")).is_none());
}

#[test]
fn a_falling_block_goes_through_plants_and_water() {
    let mut site = Site::new(true);
    site.world
        .set_block(at(1, GROUND, 0), id("strata:tall_grass"));
    site.post_and_beam(67, 0);
    site.set(at(1, 67, 0), "strata:gravel");
    site.settle();
    assert!(site.is(at(1, GROUND, 0), "strata:gravel"));
}
