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
/// Columns at `loaded` or more blocks from the origin (in x) are not loaded.
struct Plane {
    blocks: HashMap<BlockPos, BlockId>,
    loaded: i32,
}

impl Default for Plane {
    fn default() -> Self {
        Self {
            blocks: HashMap::new(),
            loaded: i32::MAX,
        }
    }
}

impl BlockAccess for Plane {
    fn block(&self, pos: BlockPos) -> Option<BlockId> {
        if pos.x.abs() >= self.loaded {
            return None;
        }
        let default = if pos.y < GROUND {
            id("strata:stone")
        } else {
            BlockId::AIR
        };
        Some(self.blocks.get(&pos).copied().unwrap_or(default))
    }

    fn set_block(&mut self, pos: BlockPos, block: BlockId) -> bool {
        let loaded = pos.x.abs() < self.loaded;
        if loaded {
            self.blocks.insert(pos, block);
        }
        loaded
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
fn rigid_blocks_never_move_and_hold_only_while_held() {
    let mut site = Site::new(true);
    site.set(at(3, 80, 3), "strata:oak_leaves");
    site.set(at(4, 80, 3), "strata:oak_planks");
    site.settle();
    assert!(site.is(at(3, 80, 3), "strata:oak_leaves"));
    assert!(site.is(at(4, GROUND, 3), "strata:oak_planks"));
}

#[test]
fn a_crafting_table_passes_support_on_until_its_pillar_goes() {
    let mut site = Site::new(true);
    site.post_and_beam(67, 0);
    site.set(at(1, 67, 0), "strata:crafting_table");
    for x in 2..=4 {
        site.set(at(x, 67, 0), "strata:oak_planks");
    }
    site.settle();
    assert!(site.is(at(4, 67, 0), "strata:oak_planks"));
    for y in (GROUND..=67).rev() {
        site.set(at(0, y, 0), "air");
    }
    site.settle();
    assert!(
        site.is(at(1, 67, 0), "strata:crafting_table"),
        "never moves"
    );
    assert!((2..=4).all(|x| site.is(at(x, GROUND, 0), "strata:oak_planks")));
}

#[test]
fn only_the_bottom_of_the_world_holds() {
    let mut site = Site::new(true);
    let top = crate::coords::WORLD_HEIGHT - 1;
    site.set(at(0, top, 0), "strata:oak_planks");
    site.settle();
    assert!(
        site.is(at(0, GROUND, 0), "strata:oak_planks"),
        "the top holds nothing"
    );
    for y in 0..4 {
        site.world.set_block(at(5, y, 5), BlockId::AIR);
    }
    site.set(at(5, 0, 5), "strata:oak_planks");
    site.set(at(5, 1, 5), "strata:sand");
    site.settle();
    assert!(site.is(at(5, 1, 5), "strata:sand"), "the bottom holds");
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
    for _ in 0..20 {
        if site.is(at(7, 50, 7), "strata:stone") {
            break;
        }
        site.sim.tick(&mut site.world, &mut site.changes);
    }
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
    let reach =
        |x| super::reach(&site.world, &rules, at(x, 68, 0), planks, DEFAULT_RADIUS).unwrap();
    assert_eq!(reach(3).left(), Some(1));
    assert_eq!(reach(3).distance, Some(3));
    let resting = super::reach(&site.world, &rules, at(2, 69, 0), planks, DEFAULT_RADIUS).unwrap();
    assert_eq!(resting.left(), Some(2));
    let hanging = super::reach(&site.world, &rules, at(2, 67, 0), planks, DEFAULT_RADIUS).unwrap();
    assert_eq!(hanging.left(), Some(1));
    assert_eq!(reach(1).left(), Some(3));
    let on_ground = super::reach(
        &site.world,
        &rules,
        at(5, GROUND, 5),
        planks,
        DEFAULT_RADIUS,
    )
    .unwrap();
    assert_eq!(on_ground.left(), Some(4));
    assert!(
        super::reach(&site.world, &rules, at(9, 70, 9), planks, DEFAULT_RADIUS)
            .unwrap()
            .left()
            .is_none()
    );
    assert!(
        super::reach(
            &site.world,
            &rules,
            at(9, 70, 9),
            id("strata:chest"),
            DEFAULT_RADIUS
        )
        .is_none()
    );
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

fn tick_until_idle(site: &mut Site) -> u32 {
    for ticks in 0..100_000 {
        if site.sim.active() == 0 {
            return ticks;
        }
        site.sim.tick(&mut site.world, &mut site.changes);
    }
    panic!("still busy");
}

/// The room of `wide_room` under 40 blocks of stone, its ceiling broken at a corner,
/// looked at with `cells_per_tick`; the world afterwards.
fn deep_cave_in(cells_per_tick: u32) -> (HashMap<BlockPos, BlockId>, u32) {
    let mut site = Site::new(true);
    site.sim.set_structure_settings(StructureSettings {
        enabled: true,
        cells_per_tick,
        ..StructureSettings::default()
    });
    for (x, z) in (0..15).flat_map(|x| (0..15).map(move |z| (x, z))) {
        for y in 20..24 {
            site.world.set_block(at(x, y, z), BlockId::AIR);
        }
    }
    site.set(at(0, 24, 0), "air");
    let ticks = tick_until_idle(&mut site);
    (site.world.blocks, ticks)
}

#[test]
fn a_structure_beyond_the_budget_is_looked_at_over_several_ticks() {
    let (whole, quick) = deep_cave_in(1_000_000);
    let (spread, slow) = deep_cave_in(500);
    assert!(slow > quick, "{slow} ticks against {quick}");
    assert!(
        whole
            .get(&at(7, 20, 7))
            .is_some_and(|&b| b == id("strata:stone"))
    );
    assert_eq!(whole, spread);
}

#[test]
fn a_budget_of_zero_still_ends() {
    let (world, _) = deep_cave_in(0);
    assert!(
        world
            .get(&at(7, 20, 7))
            .is_some_and(|&b| b == id("strata:stone"))
    );
}

#[test]
fn an_unloaded_neighbour_holds() {
    let mut site = Site::new(true);
    site.world.loaded = 16;
    site.set(at(15, 70, 0), "strata:oak_planks");
    site.settle();
    assert!(site.is(at(15, 70, 0), "strata:oak_planks"));
    site.set(at(10, 70, 0), "strata:oak_planks");
    site.settle();
    assert!(site.is(at(10, GROUND, 0), "strata:oak_planks"));
}

#[test]
fn a_falling_block_crushes_plants_and_stops_above_a_portal() {
    let mut site = Site::new(true);
    site.world.set_block(at(1, GROUND, 0), id("strata:poppy"));
    site.world.set_block(at(3, GROUND, 0), id("strata:portal"));
    site.post_and_beam(67, 0);
    site.sim.take_popped();
    site.set(at(1, 67, 0), "strata:gravel");
    site.set(at(3, 67, 0), "strata:gravel");
    site.settle();
    assert!(site.is(at(1, GROUND, 0), "strata:gravel"));
    assert!(site.is(at(3, GROUND, 0), "strata:portal"));
    assert!(site.is(at(3, GROUND + 1, 0), "strata:gravel"));
    assert_eq!(
        site.sim.take_popped(),
        vec![(at(1, GROUND, 0), id("strata:poppy"))]
    );
    let landed = site.sim.take_landed();
    assert!(landed.contains(&at(1, GROUND, 0)) && landed.contains(&at(3, GROUND + 1, 0)));
}

#[test]
fn a_torch_on_a_falling_block_pops() {
    let mut site = Site::new(true);
    site.post_and_beam(67, 4);
    let torch = content()
        .blocks
        .iter()
        .find(|(_, name, block)| {
            name.to_string().starts_with("strata:torch")
                && block
                    .attachment
                    .is_some_and(|a| a.support == crate::content::Face::West)
        })
        .map(|(key, _, _)| key)
        .unwrap();
    site.world.set_block(at(5, 67, 0), torch);
    site.sim.take_popped();
    site.set(at(1, 67, 0), "air");
    site.settle();
    assert!(site.is(at(4, GROUND, 0), "strata:oak_planks"));
    assert!(site.sim.take_popped().contains(&(at(5, 67, 0), torch)));
}

#[test]
fn the_preview_tells_a_block_that_would_rest_out_of_reach() {
    let mut site = Site::new(true);
    site.post_and_beam(68, 4);
    let rules = StructureRules::new(content());
    let glass = id("strata:glass");
    let on_beam = super::reach(&site.world, &rules, at(4, 69, 0), glass, DEFAULT_RADIUS).unwrap();
    assert!(on_beam.left().is_none() && on_beam.resting);
    let beside = super::reach(&site.world, &rules, at(5, 68, 0), glass, DEFAULT_RADIUS).unwrap();
    assert!(beside.left().is_none() && !beside.resting);
}

#[test]
fn a_huge_cave_only_caves_in_around_the_stroke() {
    let mut site = Site::new(true);
    for (x, z) in (0..61).flat_map(|x| (0..61).map(move |z| (x, z))) {
        for y in 50..54 {
            site.world.set_block(at(x, y, z), BlockId::AIR);
        }
    }
    site.set(at(0, 54, 0), "air");
    tick_until_idle(&mut site);
    let radius = i32::from(DEFAULT_RADIUS);
    let near = |pos: &BlockPos| pos.x <= radius && pos.z <= radius;
    assert!(site.changes.len() > 2, "something fell");
    assert!(site.changes.iter().all(|(pos, _)| near(pos)));
    assert!(
        site.is(at(30, 54, 30), "strata:stone"),
        "the middle stays up"
    );
}
