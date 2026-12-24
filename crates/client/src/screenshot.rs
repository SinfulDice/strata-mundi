use crate::avatar::{PlayerShot, Surroundings};
use crate::camera::Camera;
use crate::creatures::CreatureView;
use crate::mesher::{BlockTable, MeshOptions, mesh_section};
use crate::models::ModelLibrary;
use crate::particles::{ParticleSystem, ParticleTable};
use crate::render::{
    CrackDraw, Gpu, GpuError, OFFSCREEN_FORMAT, OffscreenTarget, ReadbackError, RenderOptions,
    Renderer, Target, TextureFiltering,
};
pub use crate::screens::SkinTab;
use crate::screens::{Screens, UiFrame};
use crate::settings::{GraphicsSettings, Lighting, ParticleMode, Settings};
use crate::sign_ink::SignInk;
use crate::skins::Wardrobe;
use crate::sky::{SkyFrame, sky_openness};
use crate::ui::UiAssets;
use crate::view_camera::body_hides;
use crate::world::ClientWorld;
use std::fs::File;
use std::io::BufWriter;
use std::path::{Path, PathBuf};
use std::sync::Arc;
use strata_core::content::{BlockId, Content};
use strata_core::coords::BlockPos;
use strata_core::dimension::DimensionId;
use strata_core::font::Font;
use strata_core::light::LightTable;
use strata_core::sky::Moment;
use strata_core::texture::RgbaImage;
use thiserror::Error;

#[derive(Debug, Error)]
pub enum ScreenshotError {
    #[error(transparent)]
    Gpu(#[from] GpuError),
    #[error(transparent)]
    Readback(#[from] ReadbackError),
    #[error("could not write {path}: {source}")]
    Io {
        path: PathBuf,
        source: std::io::Error,
    },
    #[error("could not encode {path}: {source}")]
    Png {
        path: PathBuf,
        source: png::EncodingError,
    },
}

/// What to render and how.
pub struct View {
    pub camera: Camera,
    pub size: (u32, u32),
    pub graphics: GraphicsSettings,
    pub sky: SkyFrame,
    pub particles: ParticleShot,
    /// Blocks drawn cracked, with their stage (from 0, see the packs' `cracks.ron`), as
    /// while breaking them.
    pub cracks: Vec<(BlockPos, usize)>,
    /// The player whose eyes are at the camera, seen only when asked for: a capture shows
    /// neither arm nor body by default.
    pub player: Option<PlayerShot>,
    /// The level of a light held by the camera's player (a lantern), 0 for none.
    pub held_light: u8,
    /// The pixel font, for what is written on signs.
    pub sign_font: Option<Font>,
    /// The player's own look; that of the packs if none.
    pub skin: Option<Arc<RgbaImage>>,
    pub menu: Option<MenuShot>,
}

/// The skin screen drawn over the capture.
pub struct MenuShot {
    pub tab: SkinTab,
    pub ui: UiAssets,
    pub settings: Settings,
    /// The skins folder.
    pub skins: PathBuf,
}

impl MenuShot {
    fn draw(
        &self,
        gpu: &Gpu,
        encoder: &mut wgpu::CommandEncoder,
        target: &OffscreenTarget,
        content: &Content,
    ) {
        let mut screens = Screens::new(
            gpu,
            OFFSCREEN_FORMAT,
            self.ui.clone(),
            content,
            self.settings.clone(),
            PathBuf::new(),
            Wardrobe::new(self.skins.clone()),
        );
        screens.show_skins(self.tab, content);
        let frame = UiFrame {
            encoder,
            view: &target.view,
            size: target.size,
            debug: &[],
            subtitles: &[],
        };
        screens.draw(gpu, frame, content, None);
    }
}

/// Particles frozen at one moment: a block broken at the start, then `seconds` of
/// simulation (drips need a few to appear).
#[derive(Debug, Clone, Copy, Default)]
pub struct ParticleShot {
    pub broken: Option<BlockPos>,
    pub seconds: f32,
}

/// Simulation step of the particles of a capture.
const PARTICLE_STEP: f32 = 1.0 / 60.0;

impl ParticleShot {
    /// Breaks the block and returns the particles thrown. A capture runs without a
    /// server: the block is removed from the client's world directly, before light and
    /// meshing (in play, only the server's `BlockChanged` does that).
    fn start(
        &self,
        content: &Content,
        world: &mut ClientWorld,
        mode: ParticleMode,
    ) -> ParticleSystem {
        let mut particles = ParticleSystem::new(ParticleTable::from_content(content), mode);
        if let Some(pos) = self.broken {
            particles.block_changed(pos, world.block_at(pos), BlockId::AIR, world);
            world.set_block(pos.x, pos.y, pos.z, BlockId::AIR);
        }
        particles
    }

    fn run(&self, particles: &mut ParticleSystem, world: &ClientWorld, camera: &Camera) {
        for _ in 0..(self.seconds / PARTICLE_STEP).round() as u32 {
            particles.update(PARTICLE_STEP, camera.position, world);
        }
    }
}

/// The sky of `dimension` at world time `time` (ticks; noon if `None`).
pub fn capture_sky(
    content: &Content,
    dimension: &DimensionId,
    time: Option<u64>,
    graphics: &GraphicsSettings,
) -> SkyFrame {
    let cycle = content.day_cycle(dimension);
    let time = time.unwrap_or_else(|| cycle.moment(Moment::Noon));
    SkyFrame::at(&content.sky(dimension), &cycle, time as f64, graphics.stars)
}

/// Renders one frame without any window (works headless with Mesa lavapipe) and saves it as PNG.
pub fn capture(
    content: &Content,
    world: &mut ClientWorld,
    view: &View,
    path: &Path,
) -> Result<(), ScreenshotError> {
    let image = render_image(content, world, view)?;
    write_png(path, &image)?;
    tracing::info!(path = %path.display(), "screenshot saved");
    Ok(())
}

/// The world is lit first, so its light is complete before meshing.
pub fn render_image(
    content: &Content,
    world: &mut ClientWorld,
    view: &View,
) -> Result<RgbaImage, ScreenshotError> {
    let eyes = &view.camera;
    let avatar = (view.player).map(|shot| (shot.avatar(content, world, eyes), shot));
    let camera = &avatar.as_ref().map_or_else(
        || eyes.clone(),
        |(_, shot)| shot.camera(content, world, eyes),
    );
    let mut particles = view
        .particles
        .start(content, world, view.graphics.particles);
    match view.graphics.lighting {
        Lighting::Full => world.compute_light(&LightTable::from_content(content)),
        Lighting::Flat => world.light_flat(),
    }
    let (gpu, _) = Gpu::open(view.graphics.api, None)?;
    let filtering = TextureFiltering::for_settings(&view.graphics);
    let mut renderer = Renderer::new(&gpu, OFFSCREEN_FORMAT, &content.textures, filtering);
    let ao = view.graphics.ambient_occlusion;
    renderer.ambient_occlusion = f32::from(u8::from(ao));
    renderer.vertical_distance = view.graphics.vertical_distance;
    renderer.options = RenderOptions::for_capture(&view.graphics);
    let position = camera.position;
    let fog_tint = world.fog_tint_at(position.x, position.z);
    let openness = sky_openness(world.sky_light_at_eyes(position));
    renderer.sky = view
        .sky
        .with_fog_tint(fog_tint.unwrap_or(glam::Vec3::ONE))
        .under_ground(openness);
    renderer.models.library = ModelLibrary::from_content(content);
    renderer.models.entities = world
        .entity_models(position, view.graphics.item_distance)
        .collect();
    renderer.models.entities.extend(world.shown_items(
        content,
        position,
        view.graphics.item_distance,
    ));
    renderer.load_creatures(&gpu, content, view.graphics.max_texture_size);
    let skin = view.skin.as_deref();
    renderer.creatures.set_custom_skin(&gpu, skin);
    let seen = CreatureView::new(content, camera, view.size, &view.graphics);
    world.show_creatures(&seen, &mut renderer.creatures.frame);
    renderer.models.ink = SignInk::new(content, view.sign_font.clone());
    renderer.models.signs = world.written_signs(
        content,
        position,
        view.graphics.sign_distance,
        view.graphics.sign_count,
    );
    renderer.models.banners = world.hung_banners(
        content,
        position,
        view.graphics.sign_distance,
        view.graphics.sign_count,
    );
    if let Some((avatar, _)) = &avatar {
        let cell = eyes.position.floor().as_ivec3();
        let feet = eyes.position - glam::DVec3::Y * strata_core::physics::EYE_HEIGHT;
        let around = Surroundings {
            content,
            camera,
            equipment: view.graphics.worn_equipment,
            body: !body_hides(camera, eyes, feet, false),
            light: world.light_at(BlockPos::new(cell.x, cell.y, cell.z)),
            hand_light: f32::from(view.graphics.held_light.level(view.held_light)),
            hands: true,
        };
        avatar.show(&around, &mut renderer);
    }
    let table = BlockTable::from_content(content);
    if world.is_inside_opaque(camera.position, &table) {
        tracing::warn!(
            position = ?camera.position,
            "camera inside a solid block: the surrounding rock is invisible from inside"
        );
    }
    let keys: Vec<_> = world.section_keys().collect();
    for key in keys {
        let mesh = mesh_section(
            &world.neighborhood(key, &table, view.graphics.biome_blend),
            &table,
            MeshOptions::from_graphics(&view.graphics),
        );
        renderer.upload_section(&gpu, key, &mesh);
    }
    let size = view.size;
    view.particles.run(&mut particles, world, camera);
    particles.write_instances(camera.position, world, &mut renderer.particles.instances);
    renderer.immersion = world.immersion(camera.position, content);
    let hand = eyes.position - glam::DVec3::Y * 0.5;
    renderer.held_light = (
        hand,
        f32::from(view.graphics.held_light.level(view.held_light)),
    );
    renderer.overlays.cracks = crack_draws(content, world, &view.cracks, camera.position);
    let target = OffscreenTarget::new(&gpu, size);
    let mut encoder = gpu.device.create_command_encoder(&Default::default());
    renderer.render(
        &gpu,
        &mut encoder,
        Target {
            view: &target.view,
            size: target.size,
        },
        camera,
        None,
    );
    if let Some(menu) = &view.menu {
        menu.draw(&gpu, &mut encoder, &target, content);
    }
    Ok(target.read(&gpu, encoder)?)
}

fn crack_draws(
    content: &Content,
    world: &ClientWorld,
    cracks: &[(BlockPos, usize)],
    eyes: glam::DVec3,
) -> Vec<CrackDraw> {
    let blocks = cracks.iter().filter_map(|&(pos, stage)| {
        let layer = content.crack_stages.get(stage)?;
        let shape = content.blocks.get(world.block_at(pos))?.hit_box()?;
        Some((pos, shape, u32::from(layer.0)))
    });
    CrackDraw::all(blocks, eyes)
}

/// PNG file contents (world captures sent to the server).
pub fn encode_png(image: &RgbaImage) -> Option<Vec<u8>> {
    let mut bytes = Vec::new();
    let mut encoder = png::Encoder::new(&mut bytes, image.width(), image.height());
    encoder.set_color(png::ColorType::Rgba);
    encoder.set_depth(png::BitDepth::Eight);
    let mut writer = encoder.write_header().ok()?;
    writer.write_image_data(image.as_bytes()).ok()?;
    writer.finish().ok()?;
    Some(bytes)
}

pub fn write_png(path: &Path, image: &RgbaImage) -> Result<(), ScreenshotError> {
    let io_error = |source| ScreenshotError::Io {
        path: path.to_owned(),
        source,
    };
    let png_error = |source| ScreenshotError::Png {
        path: path.to_owned(),
        source,
    };
    if let Some(parent) = path.parent().filter(|p| !p.as_os_str().is_empty()) {
        std::fs::create_dir_all(parent).map_err(io_error)?;
    }
    let file = File::create(path).map_err(io_error)?;
    let mut encoder = png::Encoder::new(BufWriter::new(file), image.width(), image.height());
    encoder.set_color(png::ColorType::Rgba);
    encoder.set_depth(png::BitDepth::Eight);
    let mut writer = encoder.write_header().map_err(png_error)?;
    writer
        .write_image_data(image.as_bytes())
        .map_err(png_error)?;
    writer.finish().map_err(png_error)
}
