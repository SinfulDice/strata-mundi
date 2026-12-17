use super::*;
use crate::save::BlockNames;
use std::path::Path;
use std::sync::{Arc, OnceLock};
use strata_core::content::{BlockId, Content};
use strata_core::pack::PackSet;
use strata_worldgen::{Seed, WorldgenContent};

struct Packs {
    content: Content,
    worldgen: Arc<WorldgenContent>,
}

fn packs() -> &'static Packs {
    static PACKS: OnceLock<Packs> = OnceLock::new();
    PACKS.get_or_init(|| {
        let mut errors = Vec::new();
        let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../assets/packs");
        let packs = PackSet::discover(&dir, &mut errors);
        let (content, _) = Content::load(&packs, &PackSet::default());
        let terra = "strata:terra".parse().unwrap();
        let worldgen = WorldgenContent::load(&packs, &content.blocks, &terra, &mut errors).unwrap();
        Packs {
            content,
            worldgen: Arc::new(worldgen),
        }
    })
}

fn camp() -> &'static StartCamp {
    packs().content.camp.as_ref().unwrap()
}

fn planned(seed: u64) -> (Generator, CampPlan) {
    let generator = Generator::new(Seed(seed), Arc::clone(&packs().worldgen));
    let rules = BlockRules::new(&packs().content);
    let spawn = generator.spawn_point();
    let plan = plan(&generator, camp(), spawn, &rules).unwrap();
    (generator, plan)
}

/// The block at `pos` once the plan is laid on the generated terrain.
fn block_after(generator: &Generator, plan: &CampPlan, pos: BlockPos) -> BlockId {
    let laid = plan.blocks.iter().rev().find(|(at, _)| *at == pos);
    laid.map(|&(_, block)| block).unwrap_or_else(|| {
        let column = generator.generate(pos.column());
        let (lx, lz) = (
            pos.x.rem_euclid(SECTION_SIZE),
            pos.z.rem_euclid(SECTION_SIZE),
        );
        column.get(lx as u32, pos.y, lz as u32)
    })
}

#[test]
fn the_camp_of_a_seed_is_always_the_same() {
    let (_, first) = planned(42);
    let (_, again) = planned(42);
    assert_eq!(first, again);
    let (_, other) = planned(7);
    assert_ne!(first.wake, other.wake);
}

#[test]
fn the_camp_stands_on_dry_solid_ground_near_the_spawn() {
    let rules = BlockRules::new(&packs().content);
    for seed in [1, 2, 3, 7, 42, 1234] {
        let (generator, plan) = planned(seed);
        let spawn = generator.spawn_point();
        let reach = camp().search_radius + 8;
        assert!((plan.wake.x - spawn.x).abs() <= reach, "seed {seed}");
        assert!((plan.wake.z - spawn.z).abs() <= reach, "seed {seed}");
        assert!(plan.tent.is_some() && plan.chest.is_some());
        let level = plan.wake.y - 1;
        for &(dx, dz, _) in &camp().cells {
            let origin = (plan.wake.x - camp().wake.0, plan.wake.z - camp().wake.1);
            let (x, z) = (origin.0 + dx, origin.1 + dz);
            let floor = block_after(&generator, &plan, BlockPos::new(x, level, z));
            assert!(rules.is_solid(floor), "seed {seed}: hole under ({x}, {z})");
            assert!(rules.liquid(floor).is_none(), "seed {seed}: liquid");
            for up in 1..=2 {
                let above = block_after(&generator, &plan, BlockPos::new(x, level + up, z));
                assert!(rules.liquid(above).is_none(), "seed {seed}: in water");
            }
        }
        for up in 0..2 {
            let air = block_after(
                &generator,
                &plan,
                BlockPos::new(plan.wake.x, plan.wake.y + up, plan.wake.z),
            );
            assert_eq!(air, BlockId::AIR, "seed {seed}: the sleeper has room");
        }
    }
}

#[test]
fn the_map_marks_a_deposit_nearby() {
    let (_, plan) = planned(42);
    let hint = plan.hint.unwrap();
    let r = camp().hint.as_ref().unwrap().radius;
    assert!((hint.x - plan.wake.x).abs() <= r && (hint.z - plan.wake.z).abs() <= r);
}

#[test]
fn the_camp_goes_into_the_saved_columns() {
    let (generator, plan) = planned(42);
    let names = Arc::new(BlockNames::new(&packs().content.blocks));
    let mut store = RegionStore::in_memory(names);
    build(&plan, &generator, &mut store);
    let tent = plan.tent.unwrap();
    let column = store.load(tent.column()).unwrap();
    let (lx, lz) = (
        tent.x.rem_euclid(SECTION_SIZE),
        tent.z.rem_euclid(SECTION_SIZE),
    );
    let block = column.get(lx as u32, tent.y, lz as u32);
    let id = packs().content.blocks.identifier(block).unwrap();
    assert_eq!(id.to_string(), "strata:tent");
}

fn meta(mode: GameMode, start_camp: bool) -> WorldMeta {
    let text = format!(
        "World(format: 1, game_version: \"0\", name: \"w\", seed: 1, seed_text: \"1\", \
         mode: {mode:?}, border: 1000, created: 0, last_played: 0, play_ticks: 0, \
         start_camp: {start_camp})"
    );
    ron::from_str(&text).unwrap()
}

#[test]
fn a_camp_is_laid_out_once_for_a_new_survival_player_when_the_option_is_on() {
    assert!(wanted(&meta(GameMode::Survival, true), true));
    assert!(wanted(&meta(GameMode::Adventure, true), true));
    assert!(
        !wanted(&meta(GameMode::Survival, false), true),
        "option off"
    );
    assert!(!wanted(&meta(GameMode::Creative, true), true), "creative");
    assert!(
        !wanted(&meta(GameMode::Survival, true), false),
        "known player"
    );
    let mut done = meta(GameMode::Survival, true);
    done.camp = Some(SavedCamp {
        dimension: "strata:terra".parse().unwrap(),
        tent: [0; 3],
        wake: [0; 3],
    });
    assert!(!wanted(&done, true), "already laid out");
    let older: WorldMeta = ron::from_str(
        "World(format: 1, game_version: \"0\", name: \"w\", seed: 1, seed_text: \"1\", \
         mode: Survival, border: 1000, created: 0, last_played: 0, play_ticks: 0)",
    )
    .unwrap();
    assert!(!wanted(&older, true), "older worlds have no camp");
}
