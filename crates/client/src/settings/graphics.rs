//! Graphics settings and the quality presets that fill them.

use super::api::GraphicsApi;
pub use super::preset::Preset;
pub use crate::creatures::AnimationQuality;
use serde::{Deserialize, Serialize};

/// How many plants (crossed planes) are drawn.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum Vegetation {
    #[default]
    Full,
    /// One plant in `REDUCED_SHARE`, chosen by position so it never flickers.
    Reduced,
    Off,
}

impl Vegetation {
    pub const ALL: [Vegetation; 3] = [Self::Full, Self::Reduced, Self::Off];
    pub const REDUCED_SHARE: u32 = 3;

    pub const fn id(self) -> &'static str {
        match self {
            Self::Full => "full",
            Self::Reduced => "reduced",
            Self::Off => "off",
        }
    }
}

/// How the clouds are drawn.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum CloudMode {
    Off,
    /// One flat layer: a single face per cloud cell.
    Flat,
    /// Volumes with sides, top and underside.
    #[default]
    Full,
}

impl CloudMode {
    pub const ALL: [CloudMode; 3] = [Self::Off, Self::Flat, Self::Full];

    pub const fn id(self) -> &'static str {
        match self {
            Self::Off => "off",
            Self::Flat => "flat",
            Self::Full => "full",
        }
    }
}

/// How many particles (block fragments, drips, bubbles) are drawn.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum ParticleMode {
    Off,
    /// A quarter of each burst, fewer drips, a smaller pool.
    Reduced,
    #[default]
    Full,
}

impl ParticleMode {
    pub const ALL: [ParticleMode; 3] = [Self::Off, Self::Reduced, Self::Full];

    pub const fn id(self) -> &'static str {
        match self {
            Self::Off => "off",
            Self::Reduced => "reduced",
            Self::Full => "full",
        }
    }
}

/// Map of the generation editor: its size, or none.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum MapPreview {
    Off,
    /// Half the pixels on each side, as wide an area.
    Coarse,
    #[default]
    Detailed,
}

impl MapPreview {
    pub const ALL: [MapPreview; 3] = [Self::Off, Self::Coarse, Self::Detailed];

    pub const fn id(self) -> &'static str {
        match self {
            Self::Off => "off",
            Self::Coarse => "coarse",
            Self::Detailed => "detailed",
        }
    }
}

/// How light is computed.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum Lighting {
    /// Sky and lamps, on a background thread.
    #[default]
    Full,
    /// Nothing computed: everything is lit like the open sky.
    Flat,
}

impl Lighting {
    pub const ALL: [Lighting; 2] = [Self::Full, Self::Flat];

    pub const fn id(self) -> &'static str {
        match self {
            Self::Full => "full",
            Self::Flat => "flat",
        }
    }
}

/// Every graphics option. Threads at 0 mean "automatic".
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct GraphicsSettings {
    /// Columns loaded around the player, in each direction; can change while playing.
    pub render_distance: u32,
    /// Sections meshed above and below the player's section.
    pub vertical_distance: u32,
    /// 3D image resolution, in percent of the window (the interface stays sharp).
    pub render_scale: u32,
    /// Frames per second at most; 0 = no limit.
    pub fps_limit: u32,
    pub vsync: bool,
    /// Read when the game starts.
    pub api: GraphicsApi,
    /// Vertical field of view, in degrees.
    pub fov: u32,
    pub ambient_occlusion: bool,
    pub lighting: Lighting,
    /// Light blended across each face from the cells around its corners.
    pub smooth_lighting: bool,
    /// Lifts dark areas, in percent (0 = moody, 100 = bright); the same in every preset.
    pub brightness: u32,
    /// Fades the far terrain into the sky, hiding where the world stops.
    pub fog: bool,
    /// Moving textures (water, lava, fire, portals) and liquid ripples, in the shader.
    #[serde(alias = "liquid_animation")]
    pub animated_textures: bool,
    /// Random variants by position and connected textures (glass): more faces to draw,
    /// since only identical neighbouring faces merge.
    pub texture_variants: bool,
    /// Blocks over which grass, leaf and water colours blend at biome borders (0: sharp).
    pub biome_blend: u32,
    /// Twinkling stars in the night sky.
    pub stars: bool,
    pub clouds: CloudMode,
    /// Smaller copies of textures for distant blocks (less shimmering).
    pub mipmaps: bool,
    /// Texture images larger than this side are halved on loading (0: as made); saves
    /// GPU memory with high-resolution resource packs.
    #[serde(default)]
    pub max_texture_size: u32,
    /// Anisotropic filtering: 1 (off), 2, 4, 8 or 16.
    pub anisotropy: u32,
    pub vegetation: Vegetation,
    pub particles: ParticleMode,
    /// How far items lying on the ground are drawn, in blocks.
    #[serde(default = "default_item_distance")]
    pub item_distance: u32,
    /// How far animals and monsters are drawn, in blocks.
    #[serde(default = "default_creature_distance")]
    pub creature_distance: u32,
    /// How smoothly they move their limbs.
    #[serde(default)]
    pub animation_quality: AnimationQuality,
    /// What players and creatures wear is drawn on them.
    #[serde(default = "shown")]
    pub worn_equipment: bool,
    /// How far the writing on signs is drawn, in blocks (0: never).
    #[serde(default = "default_sign_distance")]
    pub sign_distance: u32,
    /// How many signs at most have their writing drawn, the nearest first.
    #[serde(default = "default_sign_count")]
    pub sign_count: u32,
    /// How far a lantern or a torch in hand lights.
    #[serde(default)]
    pub held_light: crate::held_light::HeldLightMode,
    pub map_preview: MapPreview,
    /// Background threads for meshing.
    pub worker_threads: usize,
    /// Background threads for world generation (integrated server).
    pub generation_threads: usize,
}

impl Default for GraphicsSettings {
    fn default() -> Self {
        Self::for_preset(Preset::High)
    }
}

impl GraphicsSettings {
    pub fn for_preset(preset: Preset) -> Self {
        let (render_distance, vertical_distance, render_scale, ambient_occlusion) = match preset {
            Preset::VeryLow => (4, 3, 75, false),
            Preset::Low => (6, 4, 100, false),
            Preset::Medium => (8, 6, 100, true),
            Preset::High => (12, 8, 100, true),
            Preset::Ultra => (16, 12, 100, true),
            Preset::Ds => (6, 4, 75, true),
        };
        let threads = if preset == Preset::Ds {
            1
        } else {
            AUTO_THREADS
        };
        Self {
            render_distance,
            vertical_distance,
            render_scale,
            fps_limit: if preset == Preset::Ds { 30 } else { 0 },
            vsync: true,
            api: GraphicsApi::Auto,
            fov: 70,
            ambient_occlusion,
            lighting: Lighting::Full,
            smooth_lighting: preset != Preset::VeryLow,
            brightness: DEFAULT_BRIGHTNESS,
            fog: true,
            animated_textures: preset != Preset::VeryLow,
            texture_variants: preset != Preset::VeryLow,
            biome_blend: match preset {
                Preset::VeryLow => 0,
                Preset::Low | Preset::Ds => 1,
                Preset::Medium => 2,
                Preset::High => 3,
                Preset::Ultra => 4,
            },
            stars: preset != Preset::VeryLow,
            clouds: match preset {
                Preset::VeryLow => CloudMode::Off,
                Preset::Low | Preset::Ds => CloudMode::Flat,
                _ => CloudMode::Full,
            },
            mipmaps: !matches!(preset, Preset::VeryLow | Preset::Ds),
            max_texture_size: match preset {
                Preset::Ds => 32,
                Preset::VeryLow | Preset::Low => 64,
                _ => 0,
            },
            // Off in every preset: it smooths the pixel art up close (left to taste).
            anisotropy: 1,
            vegetation: match preset {
                Preset::VeryLow => Vegetation::Off,
                Preset::Ds => Vegetation::Reduced,
                _ => Vegetation::Full,
            },
            particles: match preset {
                Preset::VeryLow => ParticleMode::Off,
                Preset::Low | Preset::Ds => ParticleMode::Reduced,
                _ => ParticleMode::Full,
            },
            item_distance: match preset {
                Preset::VeryLow => 12,
                Preset::Low | Preset::Ds => 16,
                Preset::Medium => 24,
                Preset::High => 32,
                Preset::Ultra => 48,
            },
            creature_distance: match preset {
                Preset::VeryLow => 32,
                Preset::Low | Preset::Ds => 48,
                Preset::Medium => 64,
                Preset::High => 80,
                Preset::Ultra => 112,
            },
            animation_quality: match preset {
                Preset::VeryLow | Preset::Low | Preset::Ds => AnimationQuality::Reduced,
                _ => AnimationQuality::Full,
            },
            worn_equipment: true,
            sign_distance: match preset {
                Preset::VeryLow => 0,
                Preset::Low | Preset::Ds => 8,
                Preset::Medium => 16,
                Preset::High => 24,
                Preset::Ultra => 32,
            },
            sign_count: match preset {
                Preset::VeryLow | Preset::Low | Preset::Ds => 16,
                Preset::Medium => 32,
                Preset::High => 64,
                Preset::Ultra => 128,
            },
            held_light: match preset {
                Preset::VeryLow => crate::held_light::HeldLightMode::Off,
                Preset::Low | Preset::Ds => crate::held_light::HeldLightMode::Reduced,
                _ => crate::held_light::HeldLightMode::Full,
            },
            map_preview: match preset {
                Preset::VeryLow | Preset::Low | Preset::Ds => MapPreview::Coarse,
                _ => MapPreview::Detailed,
            },
            worker_threads: threads,
            generation_threads: threads,
        }
    }

    /// Threads to start for meshing, `AUTO_THREADS` resolved for this machine. The
    /// lighting thread takes the place of one of them when there are at least two.
    pub fn meshing_threads(&self) -> usize {
        let threads = resolve_threads(self.worker_threads);
        if self.lighting == Lighting::Full && threads >= 2 {
            threads - 1
        } else {
            threads
        }
    }

    pub fn world_threads(&self) -> usize {
        resolve_threads(self.generation_threads)
    }
}

fn default_item_distance() -> u32 {
    32
}

fn shown() -> bool {
    true
}

fn default_creature_distance() -> u32 {
    64
}

fn default_sign_distance() -> u32 {
    16
}

fn default_sign_count() -> u32 {
    32
}

/// Stored value meaning "as many as the machine allows".
pub const AUTO_THREADS: usize = 0;

/// Every core but the render and server threads, at least one (two on a 4-core N100).
/// Bounds of the range settings, shared by the options screen and file checks.
pub const RENDER_DISTANCE: (u32, u32) = (2, 32);
pub const VERTICAL_DISTANCE: (u32, u32) = (2, 16);
pub const RENDER_SCALE: (u32, u32) = (50, 200);
pub const FOV: (u32, u32) = (50, 110);
pub const BRIGHTNESS: (u32, u32) = (0, 100);
pub const BIOME_BLEND: (u32, u32) = (0, crate::mesher::MAX_BLEND_RADIUS);
pub const ITEM_DISTANCE: (u32, u32) = (4, 64);
pub const CREATURE_DISTANCE: (u32, u32) = (16, 160);
pub const SIGN_DISTANCE: (u32, u32) = (0, 48);
pub const SIGN_COUNT: (u32, u32) = (8, 256);
pub const DEFAULT_BRIGHTNESS: u32 = 50;
pub const ANISOTROPY: [u32; 5] = [1, 2, 4, 8, 16];
/// More threads than this is never useful, whatever the file says.
const MAX_THREADS: usize = 64;

impl GraphicsSettings {
    /// Values from a hand-edited file brought back into their ranges.
    pub fn sanitize(&mut self) {
        let clamp = |value: &mut u32, (min, max): (u32, u32)| *value = (*value).clamp(min, max);
        clamp(&mut self.render_distance, RENDER_DISTANCE);
        clamp(&mut self.vertical_distance, VERTICAL_DISTANCE);
        clamp(&mut self.render_scale, RENDER_SCALE);
        clamp(&mut self.fov, FOV);
        clamp(&mut self.brightness, BRIGHTNESS);
        clamp(&mut self.biome_blend, BIOME_BLEND);
        clamp(&mut self.item_distance, ITEM_DISTANCE);
        clamp(&mut self.creature_distance, CREATURE_DISTANCE);
        clamp(&mut self.sign_distance, SIGN_DISTANCE);
        clamp(&mut self.sign_count, SIGN_COUNT);
        if self.max_texture_size != 0 {
            self.max_texture_size = self.max_texture_size.clamp(16, 4096);
        }
        if !ANISOTROPY.contains(&self.anisotropy) {
            self.anisotropy = 1;
        }
        self.worker_threads = self.worker_threads.min(MAX_THREADS);
        self.generation_threads = self.generation_threads.min(MAX_THREADS);
    }
}

pub fn default_worker_threads() -> usize {
    std::thread::available_parallelism().map_or(2, |n| n.get().saturating_sub(2).max(1))
}

fn resolve_threads(chosen: usize) -> usize {
    if chosen == AUTO_THREADS {
        default_worker_threads()
    } else {
        chosen
    }
}

#[cfg(test)]
#[path = "graphics_tests.rs"]
mod tests;
