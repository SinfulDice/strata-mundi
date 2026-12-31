//! What the menus can do with worlds: list, create, open (after a backup), delete, and
//! start the integrated server for one.

use crate::cli::Args;
use crate::updates::UpdateCheck;
use crate::{content, crash, offline};
use anyhow::Context;
use glam::DVec3;
use std::path::PathBuf;
use std::sync::Arc;
use strata_client::generation::{GenerationCatalog, MapSource};
use strata_client::launcher::{LaunchError, Launcher, Panorama, RunningWorld};
use strata_client::settings::Settings;
use strata_client::ui::UiAssets;
use strata_core::content::Content;
use strata_core::coords::DEFAULT_WORLD_BORDER;
use strata_core::dimension::DimensionId;
use strata_protocol::{GameMode, NewWorld, WorldSummary};
use strata_server::save::{self, FORMAT_VERSION, SaveError, WorldFolder, WorldMeta};
use strata_server::{IntegratedServer, ServerConfig, TICKS_PER_SECOND, WorldSettings};
use strata_worldgen::{Generator, Seed, WorldgenContent};

/// Columns around the title screen camera.
const PANORAMA_RADIUS: u32 = 5;
const PANORAMA_SEED: &str = "Strata Mundi";

pub struct GameLauncher {
    pub content: Arc<Content>,
    pub worldgen: Arc<WorldgenContent>,
    pub dimension: DimensionId,
    pub saves: PathBuf,
    pub backups: PathBuf,
    pub backups_kept: usize,
    pub autosave_ticks: u64,
    pub generation_threads: usize,
    pub view_distance: u32,
    pub crash_reports: PathBuf,
    /// Running or finished; `None` when disabled.
    pub updates: Option<UpdateCheck>,
    /// Where the packs came from, to read them again.
    pub args: Args,
}

impl GameLauncher {
    /// A world that is never written (benchmarks, `--seed`).
    pub fn temporary(&self, seed: Seed) -> anyhow::Result<RunningWorld> {
        let meta = WorldMeta {
            format: FORMAT_VERSION,
            game_version: env!("CARGO_PKG_VERSION").to_owned(),
            name: String::new(),
            seed: seed.0,
            seed_text: String::new(),
            mode: GameMode::Creative,
            border: DEFAULT_WORLD_BORDER,
            created: 0,
            last_played: 0,
            play_ticks: 0,
            day_time: self.args.time.unwrap_or(0),
            day_cycle: true,
            fluids: Default::default(),
            fire: Default::default(),
            commands: Some(true),
            discover_recipes: true,
            durability: Default::default(),
            gear_mobility: true,
            storage_magnets: true,
            survival: Default::default(),
            spawn: None,
            spawn_dimension: None,
            generation: self.args.world_code.clone().unwrap_or_default(),
            on_death: Default::default(),
            hardcore: false,
            locked: false,
            commands_used: false,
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
            structure: Default::default(),
            start_camp: false,
            camp: None,
            camp_laid: false,
            advancements: true,
        };
        self.start(meta, None)
    }

    fn start(&self, meta: WorldMeta, folder: Option<WorldFolder>) -> anyhow::Result<RunningWorld> {
        tracing::info!(seed = meta.seed as i64, name = %meta.name, "starting world");
        let generator = Generator::with_settings(Seed(meta.seed), &self.worldgen, &meta.generation)
            .context("the generation settings of this world do not match the packs")?;
        let generator = Arc::new(generator);
        let (connection, server_end) = strata_protocol::local_pair();
        let config = ServerConfig {
            dimension: self.dimension.clone(),
            generator,
            content: Arc::clone(&self.content),
            generation_threads: self.generation_threads,
            view_distance: self.view_distance,
            world: WorldSettings {
                meta,
                backups: folder
                    .is_some()
                    .then(|| (self.backups.clone(), self.backups_kept)),
                folder,
                autosave_ticks: self.autosave_ticks,
            },
        };
        let server = IntegratedServer::spawn(server_end, config)
            .context("could not start the server thread")?;
        Ok(RunningWorld { connection, server })
    }

    fn start_saved(
        &self,
        folder: WorldFolder,
        meta: WorldMeta,
    ) -> Result<RunningWorld, LaunchError> {
        self.start(meta, Some(folder)).map_err(|error| {
            tracing::error!(error = format!("{error:#}"), "world not started");
            LaunchError::Unavailable
        })
    }
}

impl Launcher for GameLauncher {
    fn worlds(&self) -> Vec<WorldSummary> {
        save::list(&self.saves)
    }

    fn create(&mut self, mut world: NewWorld) -> Result<RunningWorld, LaunchError> {
        let seed = match world.seed.trim() {
            "" => crate::random_seed(),
            text => Seed::from_text(text),
        };
        world.generation =
            crate::maps::check(&self.worldgen, &world.generation).map_err(LaunchError::Settings)?;
        let now = chrono::Utc::now().timestamp();
        let (folder, meta) = save::create(&self.saves, &world, seed.0, now).map_err(reported)?;
        self.start_saved(folder, meta)
    }

    fn open(&mut self, id: &str) -> Result<RunningWorld, LaunchError> {
        let (folder, meta) = save::open(&self.saves, id).map_err(reported)?;
        crate::maps::check(&self.worldgen, &meta.generation).map_err(LaunchError::Settings)?;
        self.start_saved(folder, meta)
    }

    fn delete(&mut self, id: &str) -> Result<(), LaunchError> {
        save::delete(&self.saves, id).map_err(reported)
    }

    fn configure(&mut self, settings: &Settings) {
        let game = &settings.game;
        self.autosave_ticks = u64::from(game.autosave_minutes) * 60 * u64::from(TICKS_PER_SECOND);
        self.backups_kept = game.backups_kept as usize;
        self.generation_threads = settings.graphics.world_threads();
        self.view_distance =
            strata_client::world::requested_view_distance(settings.graphics.render_distance);
    }

    fn newer_version(&self) -> Option<String> {
        self.updates.as_ref()?.newer_version()
    }

    fn unreported_crash(&self) -> bool {
        crash::unreported(&self.crash_reports).is_some()
    }

    fn settle_crash(&mut self, report: bool) {
        let Some(path) = crash::unreported(&self.crash_reports) else {
            return;
        };
        if report {
            let opened = std::fs::read_to_string(&path)
                .map(|text| crash::issue_url(&text))
                .and_then(open::that);
            if let Err(error) = opened {
                tracing::warn!(%error, "could not open the crash report page");
            }
        }
        crash::mark_seen(&path);
    }

    fn open_folder(&self, folder: &std::path::Path) -> bool {
        // Detached: some systems only answer once the window is closed.
        let opened = open::that_detached(folder);
        if let Err(error) = &opened {
            tracing::warn!(%error, "could not open the folder");
        }
        opened.is_ok()
    }

    fn resource_packs(&self) -> Vec<String> {
        content::available_resource_packs(&self.args.resource_packs_dir)
    }

    fn reload_resources(&self, enabled: &[String]) -> Option<(Arc<Content>, UiAssets)> {
        match content::load(&self.args, &self.dimension, enabled) {
            Ok(loaded) => Some((loaded.content, loaded.ui)),
            Err(error) => {
                tracing::warn!(%error, "resources not reloaded");
                None
            }
        }
    }

    fn generation_catalog(&self) -> GenerationCatalog {
        crate::maps::catalog(&self.worldgen)
    }

    fn map_source(&self) -> Arc<dyn MapSource> {
        Arc::new(crate::maps::GeneratorMaps {
            worldgen: Arc::clone(&self.worldgen),
            threads: self.generation_threads,
        })
    }

    fn panorama(&self) -> Panorama {
        let generator = Arc::new(Generator::new(
            Seed::from_text(PANORAMA_SEED),
            Arc::clone(&self.worldgen),
        ));
        let spawn = generator.spawn_point();
        let center = DVec3::new(
            f64::from(spawn.x) + 0.5,
            f64::from(spawn.y),
            f64::from(spawn.z) + 0.5,
        );
        Panorama {
            world: offline::generate_around(&generator, center.x, center.z, PANORAMA_RADIUS),
            center,
            dimension: self.dimension.clone(),
        }
    }
}

fn reported(error: SaveError) -> LaunchError {
    tracing::error!(%error, "world unavailable");
    match error {
        SaveError::Incompatible { .. } => LaunchError::Incompatible,
        _ => LaunchError::Unavailable,
    }
}
