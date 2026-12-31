//! The saves of `test-worlds/`, one per stage of the game, from the `test_worlds/` of the
//! packs. Nothing is built in them: a save is two small files, the terrain comes back from
//! the seed.

use crate::game::{DIMENSION, Game};
use anyhow::{Context, bail};
use serde::Deserialize;
use std::path::Path;
use strata_core::dimension::DimensionId;
use strata_core::id::Identifier;
use strata_core::inventory::PlayerInventory;
use strata_core::physics::Body;
use strata_protocol::{GameMode, NewWorld};
use strata_server::save::{self, PlayerData, SavedInventory, SavedStudies};
use strata_worldgen::{Generator, Seed};

/// Half-width of the test worlds, in blocks.
const BORDER: i32 = 10_000;

#[derive(Debug, Deserialize)]
#[serde(rename = "TestWorld", deny_unknown_fields)]
struct TestWorld {
    name: String,
    seed: String,
    /// The `/kit` the player starts with; without one the world is brand new, camp included.
    #[serde(default)]
    kit: Option<Identifier>,
    /// Every recipe and statistic known, as after `/know all`.
    #[serde(default)]
    know_all: bool,
}

pub fn write(game: &Game, out: &Path) -> anyhow::Result<()> {
    let mut errors = Vec::new();
    let defs = game.packs.layered::<TestWorld>("test_worlds", &mut errors);
    if !errors.is_empty() {
        bail!("test worlds: {errors:?}");
    }
    for (id, def) in defs {
        let def = def.value;
        write_one(game, &def, out).with_context(|| format!("test world `{id}`"))?;
    }
    Ok(())
}

fn write_one(game: &Game, def: &TestWorld, out: &Path) -> anyhow::Result<()> {
    for old in save::list(out) {
        if old.name == def.name {
            save::delete(out, &old.id)?;
        }
    }
    let seed = Seed::from_text(&def.seed);
    // Dated 1970: the same files at every run.
    let (folder, mut meta) = save::create(out, &options(def), seed.0, 0)?;
    let Some(kit) = &def.kit else {
        return Ok(());
    };
    let dimension = DimensionId(DIMENSION.parse()?);
    let spawn = Generator::new(seed, game.worldgen.clone()).spawn_point();
    let feet = [
        f64::from(spawn.x) + 0.5,
        f64::from(spawn.y),
        f64::from(spawn.z) + 0.5,
    ];
    // Its kit comes from a command: the world list says so, as after `/kit`.
    meta.commands_used = true;
    meta.spawn = Some(feet);
    meta.spawn_dimension = Some(dimension.0.clone());
    folder.write_meta(&meta)?;
    let player = PlayerData {
        dimension: dimension.0,
        body: Body::at(feet.into()),
        look: [0.0; 2],
        inventory: Some(equipped(game, kit)?),
        hotbar: Vec::new(),
        selected: 0,
        boat: None,
        recipes: known(game, def),
        vitals: None,
        experience: 0,
        death: None,
        respawn_bed: None,
        statistics: Default::default(),
        mode: None,
        studies: studied(game, def),
        journal: Vec::new(),
        marks: Vec::new(),
        companions: Vec::new(),
        progress: Default::default(),
    };
    folder.write_player(&player)?;
    Ok(())
}

fn equipped(game: &Game, kit: &Identifier) -> anyhow::Result<SavedInventory> {
    let content = &game.content;
    let loadout = content.loadouts.get(kit);
    let loadout = loadout.with_context(|| format!("no loadout `{kit}`"))?;
    let mut inventory = PlayerInventory::default();
    let left = loadout.equip(&mut inventory, &content.items);
    if !left.is_empty() {
        bail!("loadout `{kit}` does not fit an empty inventory");
    }
    Ok(SavedInventory::from_inventory(&inventory, &content.items))
}

fn known(game: &Game, def: &TestWorld) -> Vec<Identifier> {
    let recipes = game.content.recipes.iter();
    let all = recipes
        .filter(|_| def.know_all)
        .map(|(_, id, _)| id.clone());
    all.collect()
}

fn studied(game: &Game, def: &TestWorld) -> SavedStudies {
    let hiding = (game.content.items.iter()).filter(|(_, _, item)| item.has_hidden_stats());
    let studied = hiding.filter(|_| def.know_all).map(|(_, id, _)| id.clone());
    SavedStudies {
        studied: studied.collect(),
        ..SavedStudies::default()
    }
}

/// A survival world with the default options, cheating commands allowed.
fn options(def: &TestWorld) -> NewWorld {
    NewWorld {
        name: def.name.clone(),
        seed: def.seed.clone(),
        mode: GameMode::Survival,
        border: BORDER,
        fluids: true,
        day_cycle: true,
        fire_spread: true,
        fire_destroy: true,
        discover_recipes: true,
        durability: Default::default(),
        gear_mobility: true,
        storage_magnets: true,
        structural_integrity: true,
        survival: Default::default(),
        generation: Default::default(),
        on_death: Default::default(),
        hardcore: false,
        away_death: Default::default(),
        monsters: true,
        wild_danger: 100,
        creature_spawning: true,
        creatures_change_blocks: true,
        monsters_break_doors: Default::default(),
        explosions_break_blocks: true,
        companion_limit: None,
        companion_death: Default::default(),
        item_lifetime: None,
        discovery: Default::default(),
        commands: true,
        start_camp: def.kit.is_none(),
        advancements: true,
    }
}
