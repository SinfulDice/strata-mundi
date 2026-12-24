//! Images for the wiki: item icons and worn pieces (no GPU needed) and one view of each biome.

use crate::offline;
use anyhow::Context;
use glam::DVec3;
use std::path::Path;
use std::sync::Arc;
use strata_client::avatar::portrait;
use strata_client::camera::Camera;
use strata_client::catalog::item_icon;
use strata_client::screenshot::{View, capture, capture_sky, write_png};
use strata_client::settings::GraphicsSettings;
use strata_core::audio;
use strata_core::content::{Content, EquipSlot};
use strata_core::dimension::DimensionId;
use strata_core::id::Identifier;
use strata_core::texture::{Rgba, RgbaImage};
use strata_worldgen::map::{self, MapArea};
use strata_worldgen::{Generator, Seed, WorldgenContent};

const ICON_SIZE: u32 = 64;
/// One of the two views of a worn piece, and how far they are turned, in degrees.
const WORN_SIZE: (u32, u32) = (160, 288);
const WORN_TURN: f32 = 30.0;
/// Same world for every release, so biome pictures only change with the generation.
const BIOME_SEED: &str = "Strata Mundi wiki";
/// Spacing of the search for a biome, and how far it goes.
const SEARCH_STEP: i32 = 48;
const SEARCH_RINGS: i32 = 160;
/// The camera stands this far back from the place it shows, on both axes.
const BACK: i32 = 110;
/// Columns generated around the camera: enough for the view, quick on the CPU.
const VIEW_RADIUS: u32 = 12;
/// The view needs this much of the same biome around it, in blocks.
const BIOME_MARGIN: i32 = 40;

/// `<dir>/<namespace>/<name>.png` for every item.
pub fn render_icons(content: &Content, dir: &Path) -> anyhow::Result<()> {
    for (_, id, item) in content.items.iter() {
        let Some(icon) = item_icon(content, item, ICON_SIZE) else {
            continue;
        };
        write_png(&image_path(dir, id), &icon)?;
    }
    tracing::info!(dir = %dir.display(), "item icons written");
    Ok(())
}

/// `<dir>/<namespace>/<name>.png` for everything seen on who wears it: the player with this
/// piece alone, from the front then from behind (no GPU needed).
pub fn render_worn(content: &Content, dir: &Path) -> anyhow::Result<()> {
    let (width, height) = WORN_SIZE;
    for (item, id, entry) in content.items.iter() {
        let Some(slot) = entry.equip.filter(|slot| EquipSlot::SEEN.contains(slot)) else {
            continue;
        };
        let mut image = RgbaImage::new(width * 2, height, Rgba([0; 4]));
        for (place, yaw) in [(0, WORN_TURN), (width, 180.0 + WORN_TURN)] {
            let side = portrait(content, None, &[(slot, item.into())], yaw, WORN_SIZE);
            image.draw(&side.context("no model of the player")?, place, 0);
        }
        write_png(&image_path(dir, id), &image)?;
    }
    tracing::info!(dir = %dir.display(), "worn pieces written");
    Ok(())
}

/// `<dir>/<namespace>/<name>-<variant>.wav` for every recipe (recordings are skipped).
pub fn render_sounds(content: &Content, dir: &Path) -> anyhow::Result<()> {
    for (_, id, sound) in content.sounds.registry.iter() {
        for index in 0..sound.def.variants {
            let buffer = audio::render(&sound.def, audio::variant_seed(sound, index));
            let path = dir
                .join(id.namespace())
                .join(format!("{}-{index}.wav", id.name()));
            if let Some(parent) = path.parent() {
                std::fs::create_dir_all(parent)?;
            }
            audio::write_wav(&path, &buffer).with_context(|| path.display().to_string())?;
        }
    }
    tracing::info!(dir = %dir.display(), "sounds written");
    Ok(())
}

/// `<dir>/<namespace>/<name>.png`: each biome seen from a little above, at the first
/// place of the reference world where it is wide enough.
pub fn render_biomes(
    content: &Arc<Content>,
    worldgen: &Arc<WorldgenContent>,
    graphics: GraphicsSettings,
    dimension: &DimensionId,
    dir: &Path,
) -> anyhow::Result<()> {
    let sky = capture_sky(content, dimension, None, &graphics);
    let generator = Arc::new(Generator::new(
        Seed::from_text(BIOME_SEED),
        Arc::clone(worldgen),
    ));
    for biome in worldgen.biomes() {
        let Some((x, z)) = find_biome(&generator, &biome.id) else {
            tracing::warn!(biome = %biome.id, "biome not found near the origin");
            continue;
        };
        let ground = |x, z| {
            generator
                .surface_height(x, z)
                .max(worldgen.terrain.sea_level)
        };
        let (ex, ez) = (x - BACK, z - BACK);
        let target = f64::from(ground(x, z));
        // Above everything between the camera and what it looks at, so nothing hides it.
        let highest = (0..=BACK / 4)
            .map(|step| ground(ex + step * 4, ez + step * 4))
            .max()
            .unwrap_or(0);
        let eye_y = (target + 60.0).max(f64::from(highest) + 24.0);
        let eye = DVec3::new(f64::from(ex), eye_y, f64::from(ez));
        let distance = f64::from(BACK) * std::f64::consts::SQRT_2;
        let pitch = ((target - eye_y) / distance).atan().to_degrees() as f32;
        let mut world = offline::generate_around(&generator, eye.x, eye.z, VIEW_RADIUS);
        let view = View {
            player: None,
            camera: Camera::new(eye, 135.0, pitch, 70.0),
            size: (960, 540),
            // The fog ends where the generated area does.
            graphics: GraphicsSettings {
                render_distance: VIEW_RADIUS,
                ..graphics.clone()
            },
            sky,
            particles: Default::default(),
            cracks: Vec::new(),
            held_light: 0,
            sign_font: None,
            skin: None,
            menu: None,
        };
        let path = image_path(dir, &biome.id);
        capture(content, &mut world, &view, &path)
            .with_context(|| format!("biome {}", biome.id))?;
    }
    tracing::info!(dir = %dir.display(), "biome views written");
    Ok(())
}

/// Top-down map of the generation centered on `--pos`.
pub fn render_map(
    generator: &Generator,
    args: &crate::cli::Args,
    path: &Path,
) -> anyhow::Result<()> {
    let [x, _, z] = args.pos.unwrap_or([0.0; 3]);
    let area = MapArea {
        center: (x as i32, z as i32),
        size: args.size,
        scale: args.map_scale,
    };
    let pixels = map::render(generator, area);
    let mut image = RgbaImage::new(area.size.0, area.size.1, Rgba([0, 0, 0, 255]));
    for (index, [r, g, b]) in pixels.into_iter().enumerate() {
        let index = index as u32;
        image.set(
            index % area.size.0,
            index / area.size.0,
            Rgba([r, g, b, 255]),
        );
    }
    Ok(write_png(path, &image)?)
}

/// Spiral outward from the origin until the biome covers a whole neighbourhood.
fn find_biome(generator: &Generator, id: &Identifier) -> Option<(i32, i32)> {
    let is = |x: i32, z: i32| &generator.sample(x, z).1.id == id;
    let wide = |x: i32, z: i32| {
        [(0, 0), (-1, -1), (1, -1), (-1, 1), (1, 1)]
            .iter()
            .all(|(dx, dz)| is(x + dx * BIOME_MARGIN, z + dz * BIOME_MARGIN))
    };
    (0..SEARCH_RINGS).find_map(|ring| {
        ring_points(ring)
            .map(|(x, z)| (x * SEARCH_STEP, z * SEARCH_STEP))
            .find(|&(x, z)| wide(x, z))
    })
}

/// The points at Chebyshev distance `ring` from the origin.
fn ring_points(ring: i32) -> impl Iterator<Item = (i32, i32)> {
    (-ring..=ring)
        .flat_map(move |x| (-ring..=ring).map(move |z| (x, z)))
        .filter(move |&(x, z)| x.abs().max(z.abs()) == ring)
}

fn image_path(dir: &Path, id: &Identifier) -> std::path::PathBuf {
    dir.join(id.namespace()).join(format!("{}.png", id.name()))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rings_surround_the_origin() {
        assert_eq!(ring_points(0).count(), 1);
        assert_eq!(ring_points(2).count(), 16);
    }
}
