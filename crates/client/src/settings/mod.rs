//! Every player setting, kept in `config/settings.toml` (edited in the options screen or
//! by hand). A missing or broken file gives the defaults; unknown values fall back.

mod api;
mod controls;
mod game;
mod graphics;
mod graphics_modes;
mod interface;
mod load;
mod preset;
mod skin;
mod sound;

pub use api::GraphicsApi;
pub use controls::{ControlSettings, DEAD_ZONE, SENSITIVITY};
pub use game::{GameSettings, MAX_PLAYER_NAME};
pub use graphics::{
    ANISOTROPY, AUTO_THREADS, AnimationQuality, BIOME_BLEND, BRIGHTNESS, CREATURE_ACTIVITY,
    CREATURE_DISTANCE, CREATURE_LIMIT, CloudMode, DEFAULT_BRIGHTNESS, FOV, GraphicsSettings,
    HEAD_COUNT, ITEM_DISTANCE, Lighting, MapPreview, ParticleMode, Preset, RENDER_DISTANCE,
    RENDER_SCALE, SIGN_COUNT, SIGN_DISTANCE, VERTICAL_DISTANCE, Vegetation, default_worker_threads,
};
pub use interface::{CAMERA_DISTANCE, ColorFilter, FontChoice, InterfaceSettings, MAX_SCALE};
pub use skin::{SkinChoice, SkinSettings};
pub use sound::{MusicFrequency, SoundSettings, SpatialAudio, VOLUME};

use serde::{Deserialize, Serialize};
use std::path::Path;
use strata_core::files::write_atomic;

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Settings {
    /// The preset the graphics come from; `None` once one of them was changed by hand.
    pub preset: Option<Preset>,
    /// The last one chosen, whatever was changed since: what cannot be read comes from it.
    pub base_preset: Preset,
    pub graphics: GraphicsSettings,
    pub interface: InterfaceSettings,
    pub controls: ControlSettings,
    pub game: GameSettings,
    pub sound: SoundSettings,
    pub skin: SkinSettings,
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            preset: Some(Preset::High),
            base_preset: Preset::High,
            graphics: GraphicsSettings::for_preset(Preset::High),
            interface: InterfaceSettings::default(),
            controls: ControlSettings::default(),
            game: GameSettings::default(),
            sound: SoundSettings::default(),
            skin: SkinSettings::default(),
        }
    }
}

impl Settings {
    pub fn save(&self, path: &Path) {
        let written = toml::to_string_pretty(self)
            .map_err(|e| e.to_string())
            .and_then(|text| write_atomic(path, text.as_bytes()).map_err(|e| e.to_string()));
        if let Err(error) = written {
            tracing::warn!(path = %path.display(), %error, "settings not saved");
        }
    }

    pub fn apply_preset(&mut self, preset: Preset) {
        self.preset = Some(preset);
        self.base_preset = preset;
        let GraphicsSettings {
            brightness,
            dark_nights,
            api,
            ..
        } = self.graphics;
        self.graphics = GraphicsSettings {
            brightness,
            dark_nights,
            api,
            ..GraphicsSettings::for_preset(preset)
        };
        self.sound.spatial = SpatialAudio::for_preset(preset);
    }
}
