#![cfg_attr(all(windows, not(debug_assertions)), windows_subsystem = "windows")]

mod cli;
mod content;
mod crash;
mod launcher;
mod logging;
mod maps;
mod music_render;
mod offline;
mod paths;
mod renders;
mod updates;

use clap::Parser;
use glam::DVec3;
use launcher::GameLauncher;
use std::path::{Path, PathBuf};
use std::sync::Arc;
use strata_client::avatar::PlayerShot;
use strata_client::bench::{BenchConfig, BenchScene};
use strata_client::camera::Camera;
use strata_client::launcher::Launcher;
use strata_client::screenshot::{MenuShot, ParticleShot, View, capture, capture_sky};
use strata_client::settings::{
    GraphicsSettings, InterfaceSettings, Preset, Settings, SkinChoice, SkinSettings,
};
use strata_client::skins::Wardrobe;
use strata_client::texture_sheet::write_texture_sheet;
use strata_client::{ClientConfig, DEFAULT_FOV, run};
use strata_core::content::{Content, EquipSlot, ItemId};
use strata_core::coords::BlockPos;
use strata_core::dimension::DimensionId;
use strata_core::id::Identifier;
use strata_core::physics::EYE_HEIGHT;
use strata_core::rng::Rng;
use strata_core::texture::RgbaImage;
use strata_worldgen::{Generator, Seed};

fn main() -> anyhow::Result<()> {
    let args = cli::Args::parse();
    let data = paths::data_dir(args.data_dir.clone());
    let crash_reports = data.join("crash-reports");
    crash::install(crash_reports.clone(), logging::init()?);
    tracing::info!(version = env!("CARGO_PKG_VERSION"), "starting Strata Mundi");
    let dimension = DimensionId(args.dimension.clone());
    let settings_path = data.join("config/settings.toml");
    let mut settings = settings_for(&args, &settings_path);
    // Tools render the base packs only, whatever the player enabled.
    let tool = args.texture_sheet.is_some()
        || args.screenshot.is_some()
        || args.render_icons.is_some()
        || args.render_worn.is_some()
        || args.render_sounds.is_some()
        || args.render_music.is_some()
        || args.render_biomes.is_some()
        || args.map.is_some();
    let saved_packs = if tool {
        Vec::new()
    } else {
        settings.game.resource_packs.clone()
    };
    let loaded = content::load(&args, &dimension, &saved_packs)?;
    let tool_preset = args.preset.unwrap_or(Preset::High);
    let api = args.backend.unwrap_or(settings.graphics.api);
    let graphics = GraphicsSettings {
        api,
        ..GraphicsSettings::for_preset(tool_preset)
    };
    if let Some(dir) = &args.render_icons {
        return renders::render_icons(&loaded.content, dir);
    }
    if let Some(dir) = &args.render_worn {
        return renders::render_worn(&loaded.content, dir);
    }
    if let Some(dir) = &args.render_sounds {
        return renders::render_sounds(&loaded.content, dir);
    }
    if let Some(dir) = &args.render_music {
        return music_render::render_music(&loaded.content, dir);
    }
    if let Some(dir) = &args.render_biomes {
        let ultra = GraphicsSettings {
            api,
            ..GraphicsSettings::for_preset(Preset::Ultra)
        };
        let dimension = DimensionId(args.dimension.clone());
        return renders::render_biomes(&loaded.content, &loaded.worldgen, ultra, &dimension, dir);
    }
    if let Some(path) = &args.texture_sheet {
        return Ok(write_texture_sheet(
            &loaded.content,
            &mut content::preview(&loaded),
            path,
        )?);
    }
    let seed = args
        .seed
        .as_deref()
        .map_or_else(random_seed, Seed::from_text);
    tracing::info!(seed = seed.0 as i64, "world seed");
    let generation = args.world_code.clone().unwrap_or_default();
    let generator = Arc::new(Generator::with_settings(
        seed,
        &loaded.worldgen,
        &generation,
    )?);
    if let Some(path) = &args.map {
        return renders::render_map(&generator, &args, path);
    }
    if let Some(path) = &args.screenshot {
        settings.skin = skin_settings(&loaded.content, args.skin.as_deref());
        let skins = data.join(SKINS);
        let mut wardrobe = Wardrobe::new(skins.clone());
        wardrobe.put_on(&settings.skin, &loaded.content);
        let menu = args.skin_menu.map(|tab| MenuShot {
            tab,
            ui: loaded.ui.clone(),
            settings,
            skins,
        });
        let skin = wardrobe.worn().cloned();
        let look = (skin, menu);
        return screenshot(&args, &loaded, &generator, (graphics, look), path);
    }
    let bench = args
        .bench_scene
        .as_deref()
        .map(|name| load_bench(&loaded.assets, name, tool_preset, args.report_dir.clone()))
        .transpose()?;
    tracing::info!(path = %data.display(), "data folder");
    if bench.is_some() {
        settings.graphics.vsync = false;
        settings.graphics.fps_limit = 0;
    }
    let content = Arc::new(loaded.content);
    let direct = bench.is_some() || args.seed.is_some();
    let mut launcher = GameLauncher {
        content: Arc::clone(&content),
        worldgen: Arc::clone(&loaded.worldgen),
        dimension,
        saves: data.join("saves"),
        backups: data.join("backups"),
        backups_kept: 0,
        autosave_ticks: 0,
        generation_threads: 1,
        view_distance: 2,
        crash_reports,
        updates: (settings.game.check_updates && !direct).then(updates::UpdateCheck::start),
        args: args.clone(),
    };
    launcher.configure(&settings);
    let start = direct.then(|| launcher.temporary(seed)).transpose()?;
    Ok(run(ClientConfig {
        content,
        ui: loaded.ui,
        settings,
        settings_path,
        music_cache: data.join("cache").join("music"),
        skins: data.join(SKINS),
        bench,
        launcher: Box::new(launcher),
        start,
        api,
    })?)
}

/// The saved settings, with the command line on top (`--preset`, `--lang`). Benchmarks
/// then run without frame limit or VSync, so they measure the machine.
fn settings_for(args: &cli::Args, path: &Path) -> Settings {
    let mut settings = Settings::load(path);
    if let Some(preset) = args.preset {
        settings.apply_preset(preset);
    }
    if let Some(language) = &args.lang {
        settings.interface.language.clone_from(language);
    }
    settings
}

/// Pictures the player adds, in the data folder.
const SKINS: &str = "skins";

/// The player's skin in a capture, and the screen that changes it.
type PlayerLook = (Option<Arc<RgbaImage>>, Option<MenuShot>);

/// The look `--skin` names.
fn skin_settings(content: &Content, skin: Option<&str>) -> SkinSettings {
    let Some(skin) = skin else {
        return SkinSettings::default();
    };
    match skin.parse() {
        Ok(seed) => SkinSettings {
            worn: SkinChoice::Made,
            design: content.skin_maker.random(&mut Rng::new(seed)),
            ..SkinSettings::default()
        },
        Err(_) => SkinSettings {
            worn: SkinChoice::File,
            file: skin.to_owned(),
            ..SkinSettings::default()
        },
    }
}

/// With `--seed`, a freshly generated world around `--pos` (or the spawn point);
/// without it, the `--scene` diorama.
fn screenshot(
    args: &cli::Args,
    loaded: &content::Loaded,
    generator: &Arc<Generator>,
    (graphics, (skin, menu)): (GraphicsSettings, PlayerLook),
    path: &Path,
) -> anyhow::Result<()> {
    let (mut world, position) = if args.seed.is_some() {
        let position = args.pos.unwrap_or_else(|| {
            let spawn = generator.spawn_point();
            [
                f64::from(spawn.x) + 0.5,
                f64::from(spawn.y) + EYE_HEIGHT,
                f64::from(spawn.z) + 0.5,
            ]
        });
        let world = offline::generate_around(
            generator,
            position[0],
            position[2],
            graphics.render_distance,
        );
        (world, position)
    } else {
        (
            content::scene(loaded, &args.scene),
            args.pos.unwrap_or([-12.0, 15.5, 14.0]),
        )
    };
    let dimension = DimensionId(args.dimension.clone());
    let view = View {
        camera: camera(position, args),
        size: args.size,
        sky: capture_sky(&loaded.content, &dimension, args.time, &graphics),
        graphics,
        particles: ParticleShot {
            broken: args.break_block.map(|[x, y, z]| BlockPos::new(x, y, z)),
            seconds: args.particles.unwrap_or(0.0),
        },
        cracks: args
            .crack
            .iter()
            .map(|&[x, y, z, stage]| (BlockPos::new(x, y, z), stage.unsigned_abs() as usize))
            .collect(),
        player: player_shot(&loaded.content, args),
        held_light: held_light(&loaded.content, args.hold.as_ref()),
        sign_font: Some(loaded.ui.font.font(1)),
        skin,
        menu,
    };
    Ok(capture(&loaded.content, &mut world, &view, path)?)
}

/// The player `--view` shows.
fn player_shot(content: &Content, args: &cli::Args) -> Option<PlayerShot> {
    let item = |id: &Option<Identifier>| {
        let id = id.as_ref()?;
        let item = content.items.key(id);
        if item.is_none() {
            tracing::warn!(%id, "unknown item");
        }
        item
    };
    let worn: Vec<_> = (args.wear.iter())
        .filter_map(|id| item(&Some(id.clone())))
        .collect();
    let piece = |slot| {
        let fits = |&item: &ItemId| content.items.get(item).and_then(|i| i.equip) == Some(slot);
        worn.iter().copied().find(fits)
    };
    Some(PlayerShot {
        mode: args.view?,
        pose: args.pose,
        held: [item(&args.hold), item(&args.hold_off)],
        worn: EquipSlot::SEEN.map(|slot| piece(slot).map(Into::into)),
        distance: (args.away)
            .unwrap_or_else(|| f64::from(InterfaceSettings::default().camera_distance)),
    })
}

/// The light of the item `--hold` names (0 without one, or for an item giving none).
fn held_light(content: &Content, item: Option<&strata_core::id::Identifier>) -> u8 {
    item.and_then(|id| {
        content
            .items
            .get(content.items.key(id)?)?
            .utility
            .held_light
    })
    .unwrap_or(0)
}

fn load_bench(
    assets: &Path,
    name: &str,
    preset: Preset,
    report_dir: PathBuf,
) -> anyhow::Result<BenchConfig> {
    let scene = BenchScene::load(&assets.join("bench-scenes").join(format!("{name}.ron")))?;
    Ok(BenchConfig {
        scene_name: name.to_owned(),
        scene,
        preset: preset.id().to_owned(),
        report_dir,
    })
}

fn camera([x, y, z]: [f64; 3], args: &cli::Args) -> Camera {
    let [yaw, pitch] = args.look.unwrap_or([0.0, -20.0]);
    Camera::new(DVec3::new(x, y, z), yaw, pitch, DEFAULT_FOV)
}

/// Like Minecraft, a world without a chosen seed gets a random one.
pub fn random_seed() -> Seed {
    let nanos = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map_or(0, |d| d.as_nanos());
    Seed((nanos as u64) ^ ((nanos >> 64) as u64)).mixed()
}
