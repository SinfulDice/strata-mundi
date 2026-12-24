//! Every player setting, kept in `config/settings.toml` (edited in the options screen or
//! by hand). A missing or broken file gives the defaults; unknown values fall back.

mod api;
mod controls;
mod game;
mod graphics;
mod graphics_modes;
mod interface;
mod preset;
mod skin;
mod sound;

pub use api::GraphicsApi;
pub use controls::{ControlSettings, DEAD_ZONE, SENSITIVITY};
pub use game::{GameSettings, MAX_PLAYER_NAME};
pub use graphics::{
    ANISOTROPY, AUTO_THREADS, AnimationQuality, BIOME_BLEND, BRIGHTNESS, CREATURE_DISTANCE,
    CloudMode, DEFAULT_BRIGHTNESS, FOV, GraphicsSettings, ITEM_DISTANCE, Lighting, MapPreview,
    ParticleMode, Preset, RENDER_DISTANCE, RENDER_SCALE, SIGN_COUNT, SIGN_DISTANCE,
    VERTICAL_DISTANCE, Vegetation, default_worker_threads,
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
    pub fn load(path: &Path) -> Self {
        let Ok(text) = std::fs::read_to_string(path) else {
            return Self::default();
        };
        let mut settings: Self = toml::from_str(&text).unwrap_or_else(|error| {
            tracing::warn!(path = %path.display(), %error, "settings partly ignored");
            Self::readable_part(&text)
        });
        settings.fill_new_graphics(&text);
        settings.interface.sanitize();
        settings.graphics.sanitize();
        settings.controls.sanitize();
        settings.sound.sanitize();
        settings
    }

    /// Without the sections that cannot be read: one mistake must not cost the others.
    fn readable_part(text: &str) -> Self {
        let mut saved = toml::from_str::<toml::Table>(text).unwrap_or_default();
        let graphics = saved.contains_key("graphics");
        saved.retain(|name, value| {
            let alone = toml::Table::from_iter([(name.to_owned(), value.clone())]);
            let read = alone.try_into::<Self>();
            if read.is_err() {
                tracing::warn!(section = name, "settings back to their defaults");
            }
            read.is_ok()
        });
        let lost_graphics = graphics && !saved.contains_key("graphics");
        let mut settings = saved.try_into::<Self>().unwrap_or_default();
        if lost_graphics {
            settings.graphics =
                GraphicsSettings::for_preset(settings.preset.unwrap_or(Preset::High));
        }
        settings
    }

    /// Settings saved before an option existed take it from their preset (a DS keeps a
    /// light setting), not from the default one.
    fn fill_new_graphics(&mut self, text: &str) {
        let saved = toml::from_str::<toml::Table>(text).ok();
        let graphics = saved.as_ref().and_then(|t| t.get("graphics")?.as_table());
        let has = |key: &str| graphics.is_some_and(|g| g.contains_key(key));
        let preset = GraphicsSettings::for_preset(self.preset.unwrap_or(Preset::High));
        if !has("held_light") {
            self.graphics.held_light = preset.held_light;
        }
    }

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
        let (brightness, api) = (self.graphics.brightness, self.graphics.api);
        self.graphics = GraphicsSettings {
            brightness,
            api,
            ..GraphicsSettings::for_preset(preset)
        };
        self.sound.spatial = SpatialAudio::for_preset(preset);
    }
}

#[cfg(test)]
#[allow(clippy::unwrap_used)]
mod tests {
    use super::*;

    #[test]
    fn a_ds_saved_before_the_held_light_gets_a_reduced_one() {
        let dir = std::env::temp_dir().join(format!("strata-held-{}", std::process::id()));
        let path = dir.join("settings.toml");
        std::fs::create_dir_all(&dir).unwrap();
        std::fs::write(&path, "preset = \"ds\"\n[graphics]\nfov = 80\n").unwrap();
        let held = Settings::load(&path).graphics.held_light;
        std::fs::remove_dir_all(&dir).ok();
        assert_eq!(held, crate::held_light::HeldLightMode::Reduced);
    }

    #[test]
    fn settings_round_trip_through_toml() {
        let dir = std::env::temp_dir().join(format!("strata-settings-{}", std::process::id()));
        let path = dir.join("settings.toml");
        let mut settings = Settings::default();
        settings.apply_preset(Preset::Ds);
        settings.interface.hud.insert("hotbar".into(), (4, -10));
        settings.controls.invert_y = true;
        settings.interface.view = crate::view_camera::ViewMode::Front;
        settings.interface.camera_distance = 6;
        settings.interface.view_bobbing = false;
        settings.controls.bindings.rebind(
            crate::input::Action::Jump,
            crate::input::Binding::Key(winit::keyboard::KeyCode::KeyJ),
        );
        settings.save(&path);
        assert_eq!(Settings::load(&path), settings);
        std::fs::write(&path, "[graphics]\nfov = \"wide\"\n").unwrap();
        assert_eq!(
            Settings::load(&path),
            Settings::default(),
            "broken file: defaults"
        );
        std::fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn a_section_that_cannot_be_read_leaves_the_others() {
        let dir = std::env::temp_dir().join(format!("strata-partly-{}", std::process::id()));
        let path = dir.join("settings.toml");
        let mut settings = Settings::default();
        settings.apply_preset(Preset::Ds);
        settings.controls.invert_y = true;
        settings.controls.bindings.rebind(
            crate::input::Action::Jump,
            crate::input::Binding::Key(winit::keyboard::KeyCode::KeyJ),
        );
        settings.save(&path);
        let good = std::fs::read_to_string(&path).unwrap();
        for bad in [
            "worn = \"hat\"",
            "file = 3",
            "[skin.design.parts]\nTail = \"strata:long\"",
            "[skin.design.colors]\n\"strata:hair\" = \"reddish\"",
        ] {
            let mut saved: toml::Table = toml::from_str(&good).unwrap();
            let skin: toml::Table = toml::from_str(&format!("[skin]\n{bad}\n")).unwrap();
            saved.extend(skin);
            std::fs::write(&path, saved.to_string()).unwrap();
            assert_eq!(Settings::load(&path), settings, "{bad}");
        }
        let mut saved: toml::Table = toml::from_str(&good).unwrap();
        let graphics: toml::Table = toml::from_str("[graphics]\nfov = \"wide\"").unwrap();
        saved.extend(graphics);
        std::fs::write(&path, saved.to_string()).unwrap();
        assert_eq!(Settings::load(&path), settings, "those of its preset");
        std::fs::remove_dir_all(dir).unwrap();
    }
}
