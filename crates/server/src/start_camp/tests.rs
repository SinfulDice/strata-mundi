use super::*;
use crate::save::BlockNames;
use std::path::Path;
use std::sync::{Arc, OnceLock};
use strata_core::content::{BlockId, Content};
use strata_core::generation::WorldgenSettings;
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

fn planned_in(generator: Generator) -> (Generator, CampPlan, Generated) {
    let rules = BlockRules::new(&packs().content);
    let spawn = generator.spawn_point();
    let (plan, columns) = plan(&generator, camp(), spawn, &rules).unwrap();
    (generator, plan, columns)
}

fn planned(seed: u64) -> (Generator, CampPlan) {
    let (generator, plan, _) =
        planned_in(Generator::new(Seed(seed), Arc::clone(&packs().worldgen)));
    (generator, plan)
}

fn jungle(seed: u64) -> Generator {
    single_biome(seed, "strata:jungle")
}

fn single_biome(seed: u64, biome: &str) -> Generator {
    let settings = WorldgenSettings {
        world_type: "strata:single_biome".parse().unwrap(),
        biome: Some(biome.parse().unwrap()),
        ..WorldgenSettings::default()
    };
    Generator::with_settings(Seed(seed), &packs().worldgen, &settings).unwrap()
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
    for seed in [1, 2, 3, 7, 42, 1234] {
        let (generator, plan) = planned(seed);
        assert_stands(&generator, &plan, &format!("seed {seed}"));
    }
}

#[test]
fn in_a_dense_jungle_the_camp_cuts_the_leaves_above_it() {
    let leaves = packs()
        .content
        .blocks
        .key(&"strata:jungle_leaves".parse().unwrap())
        .unwrap();
    for seed in [5, 42, 77] {
        let (generator, plan, _) = planned_in(jungle(seed));
        let case = format!("jungle {seed}");
        assert_stands(&generator, &plan, &case);
        for &(dx, dz, _) in &camp().cells {
            let origin = (plan.wake.x - camp().wake.0, plan.wake.z - camp().wake.1);
            for up in 0..3 {
                let pos = BlockPos::new(origin.0 + dx, plan.wake.y + up, origin.1 + dz);
                assert_ne!(block_after(&generator, &plan, pos), leaves, "{case}");
            }
        }
    }
}

/// Every cell on dry solid ground, out of the water, the sleeper with room.
fn assert_stands(generator: &Generator, plan: &CampPlan, case: &str) {
    let rules = BlockRules::new(&packs().content);
    let spawn = generator.spawn_point();
    let reach = camp().search_radius + 8;
    assert!((plan.wake.x - spawn.x).abs() <= reach, "{case}");
    assert!((plan.wake.z - spawn.z).abs() <= reach, "{case}");
    assert!(plan.tent.is_some() && plan.chest.is_some());
    let level = plan.wake.y - 1;
    let origin = (plan.wake.x - camp().wake.0, plan.wake.z - camp().wake.1);
    for &(dx, dz, _) in &camp().cells {
        let (x, z) = (origin.0 + dx, origin.1 + dz);
        let floor = block_after(generator, plan, BlockPos::new(x, level, z));
        assert!(rules.is_solid(floor), "{case}: hole under ({x}, {z})");
        assert!(rules.liquid(floor).is_none(), "{case}: liquid");
        for up in 1..=2 {
            let above = block_after(generator, plan, BlockPos::new(x, level + up, z));
            assert!(rules.liquid(above).is_none(), "{case}: in water");
        }
    }
    for up in 0..2 {
        let pos = BlockPos::new(plan.wake.x, plan.wake.y + up, plan.wake.z);
        let air = block_after(generator, plan, pos);
        assert_eq!(air, BlockId::AIR, "{case}: the sleeper has room");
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
fn the_map_never_marks_a_deposit_under_the_sea() {
    for seed in [1, 2, 3, 7, 42, 1234] {
        let (generator, plan) = planned(seed);
        let sea_level = generator.content().terrain.sea_level;
        if let Some(hint) = plan.hint {
            assert!(hint.y > sea_level, "seed {seed}: {hint:?}");
        }
    }
}

#[test]
fn the_camp_goes_into_the_saved_columns() {
    let (_, plan, columns) = planned_in(Generator::new(Seed(42), Arc::clone(&packs().worldgen)));
    let names = Arc::new(BlockNames::new(&packs().content.blocks));
    let mut store = RegionStore::in_memory(names);
    build(&plan, columns, &mut store);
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
        tent: Some([0; 3]),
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

#[test]
fn a_camp_is_never_laid_out_twice_even_once_its_tent_is_gone() {
    let generator = Generator::new(Seed(42), Arc::clone(&packs().worldgen));
    let rules = BlockRules::new(&packs().content);
    let mut meta = meta(GameMode::Survival, true);
    let spawn = generator.spawn_point();
    meta.spawn = Some([f64::from(spawn.x), f64::from(spawn.y), f64::from(spawn.z)]);
    let terra = "strata:terra".parse().unwrap();
    let (plan, _) = found(&mut meta, &generator, camp(), &rules, &terra).unwrap();
    assert!(!plan.blocks.is_empty());
    assert!(meta.camp_laid && meta.camp.is_some());
    meta.camp = None;
    assert!(
        !wanted(&meta, true),
        "the tent broken, the camp is not laid again"
    );
}

#[test]
fn with_no_dry_ground_the_player_wakes_at_the_spawn_with_the_supplies() {
    let generator = single_biome(42, "strata:deep_ocean");
    let rules = BlockRules::new(&packs().content);
    let sea_level = generator.content().terrain.sea_level;
    let x = (0..4096)
        .step_by(16)
        .find(|&x| generator.surface_height(x, 0) < sea_level - 8)
        .unwrap();
    let spawn = BlockPos::new(x, sea_level + 1, 0);
    let mut meta = meta(GameMode::Survival, true);
    meta.spawn = Some([f64::from(x), f64::from(spawn.y), 0.0]);
    let at_sea = StartCamp {
        search_radius: 0,
        ..camp().clone()
    };
    assert!(plan(&generator, &at_sea, spawn, &rules).is_none());
    let terra = "strata:terra".parse().unwrap();
    let (bare, _) = found(&mut meta, &generator, &at_sea, &rules, &terra).unwrap();
    assert!(bare.blocks.is_empty() && bare.chest.is_none() && bare.tent.is_none());
    assert_eq!(bare.wake, spawn);
    assert!(meta.camp_laid && meta.camp.is_none());
    assert!(!wanted(&meta, true));
}
