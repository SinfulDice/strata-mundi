//! Every setting of the options screen: how its value reads and how a step changes it.

use super::super::menu::Shared;
use super::ranges::{cycle, cycle_threads, range_slot};
use crate::held_light::HeldLightMode;
use crate::settings::{
    ANISOTROPY, BIOME_BLEND, BRIGHTNESS, CAMERA_DISTANCE, CREATURE_DISTANCE, DEAD_ZONE, FOV,
    ITEM_DISTANCE, RENDER_DISTANCE, RENDER_SCALE, SENSITIVITY, SIGN_COUNT, SIGN_DISTANCE,
    VERTICAL_DISTANCE, VOLUME,
};
use crate::settings::{
    AUTO_THREADS, AnimationQuality, CloudMode, ColorFilter, FontChoice, GraphicsApi, Lighting,
    MapPreview, MusicFrequency, ParticleMode, Preset, Settings, SpatialAudio, Vegetation,
    default_worker_threads,
};
use crate::view_camera::ViewMode;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Setting {
    Preset,
    RenderDistance,
    VerticalDistance,
    RenderScale,
    FpsLimit,
    Vsync,
    Api,
    Fov,
    AmbientOcclusion,
    Lighting,
    SmoothLighting,
    Brightness,
    Fog,
    AnimatedTextures,
    TextureVariants,
    BiomeBlend,
    CreatureDistance,
    AnimationQuality,
    ItemDistance,
    SignDistance,
    SignCount,
    HeldLight,
    Stars,
    Clouds,
    Mipmaps,
    MaxTextureSize,
    Anisotropy,
    Vegetation,
    Particles,
    MapPreview,
    MeshThreads,
    WorldThreads,
    MasterVolume,
    BlocksVolume,
    AmbientVolume,
    MusicVolume,
    MusicFrequency,
    Subtitles,
    SpatialAudio,
    Language,
    Scale,
    Font,
    ColorFilter,
    View,
    CameraDistance,
    ViewBobbing,
    ReduceCamera,
    HurtShake,
    HurtFlash,
    TemperatureEdges,
    ShowMana,
    HeadingStrip,
    Coordinates,
    AdvancementToasts,
    PauseInMenus,
    BlockName,
    AttackIndicator,
    ReachPreview,
    EditHud,
    MouseSensitivity,
    StickSensitivity,
    InvertY,
    DeadZone,
    AutoJump,
    StepUp,
    ResetKeys,
    CheckUpdates,
    Autosave,
    Backups,
    IdleUnfocused,
}

pub use super::lists::{CONTROLS, GAME, GRAPHICS, INTERFACE, SOUND};

const FPS_LIMITS: [u32; 6] = [0, 30, 60, 120, 144, 240];
const TEXTURE_SIZES: [u32; 6] = [0, 16, 32, 64, 128, 256];
pub(super) const BACKUPS: (u32, u32) = (0, 10);
const AUTOSAVE: [u32; 7] = [0, 1, 2, 5, 10, 15, 30];
const HURT_SHAKES: [u32; 5] = [0, 25, 50, 75, 100];

pub fn setting_key(setting: Setting) -> String {
    kebab_key("option", &format!("{setting:?}"))
}

/// `("action", "Hotbar1")` → `action-hotbar-1`.
pub fn kebab_key(prefix: &str, name: &str) -> String {
    let mut key = String::from(prefix);
    for ch in name.chars() {
        if ch.is_uppercase() || ch.is_ascii_digit() {
            key.push('-');
        }
        key.extend(ch.to_lowercase());
    }
    key
}

fn on_off(shared: &Shared<'_>, value: bool) -> String {
    shared.tr(if value { "ui-on" } else { "ui-off" })
}

fn threads_label(shared: &Shared<'_>, threads: usize) -> String {
    if threads == AUTO_THREADS {
        shared.tr("option-auto")
    } else {
        threads.to_string()
    }
}

/// Text of the value and, for ranges, the gauge position.
pub fn value(setting: Setting, s: &Settings, shared: &Shared<'_>) -> (String, Option<f32>) {
    let (g, i, c, game) = (&s.graphics, &s.interface, &s.controls, &s.game);
    let gauge =
        |v: u32, (min, max): (u32, u32)| Some(v.saturating_sub(min) as f32 / (max - min) as f32);
    match setting {
        Setting::Preset => (
            shared.tr(&s
                .preset
                .map_or("preset-custom".to_owned(), |p| format!("preset-{}", p.id()))),
            None,
        ),
        Setting::RenderDistance => (
            g.render_distance.to_string(),
            gauge(g.render_distance, RENDER_DISTANCE),
        ),
        Setting::VerticalDistance => (
            g.vertical_distance.to_string(),
            gauge(g.vertical_distance, VERTICAL_DISTANCE),
        ),
        Setting::RenderScale => (
            format!("{} %", g.render_scale),
            gauge(g.render_scale, RENDER_SCALE),
        ),
        Setting::FpsLimit if g.fps_limit == 0 => (shared.tr("option-unlimited"), None),
        Setting::FpsLimit => (g.fps_limit.to_string(), None),
        Setting::Vsync => (on_off(shared, g.vsync), None),
        Setting::Api => (shared.tr(&format!("api-{}", g.api.id())), None),
        Setting::Fov => (format!("{}°", g.fov), gauge(g.fov, FOV)),
        Setting::AmbientOcclusion => (on_off(shared, g.ambient_occlusion), None),
        Setting::Lighting => (shared.tr(&format!("lighting-{}", g.lighting.id())), None),
        Setting::SmoothLighting => (on_off(shared, g.smooth_lighting), None),
        Setting::Brightness => (
            format!("{} %", g.brightness),
            gauge(g.brightness, BRIGHTNESS),
        ),
        Setting::Fog => (on_off(shared, g.fog), None),
        Setting::AnimatedTextures => (on_off(shared, g.animated_textures), None),
        Setting::TextureVariants => (on_off(shared, g.texture_variants), None),
        Setting::BiomeBlend if g.biome_blend == 0 => (shared.tr("ui-off"), None),
        Setting::BiomeBlend => (g.biome_blend.to_string(), gauge(g.biome_blend, BIOME_BLEND)),
        Setting::CreatureDistance => (
            g.creature_distance.to_string(),
            gauge(g.creature_distance, CREATURE_DISTANCE),
        ),
        Setting::AnimationQuality => (
            shared.tr(&format!("animation-quality-{}", g.animation_quality.id())),
            None,
        ),
        Setting::ItemDistance => (
            g.item_distance.to_string(),
            gauge(g.item_distance, ITEM_DISTANCE),
        ),
        Setting::SignDistance if g.sign_distance == 0 => (shared.tr("ui-off"), None),
        Setting::SignDistance => (
            g.sign_distance.to_string(),
            gauge(g.sign_distance, SIGN_DISTANCE),
        ),
        Setting::Stars => (on_off(shared, g.stars), None),
        Setting::Clouds => (shared.tr(&format!("clouds-{}", g.clouds.id())), None),
        Setting::Mipmaps => (on_off(shared, g.mipmaps), None),
        Setting::SignCount => (g.sign_count.to_string(), gauge(g.sign_count, SIGN_COUNT)),
        Setting::MaxTextureSize if g.max_texture_size == 0 => (shared.tr("option-unlimited"), None),
        Setting::MaxTextureSize => (g.max_texture_size.to_string(), None),
        Setting::Anisotropy if g.anisotropy <= 1 => (shared.tr("ui-off"), None),
        Setting::Anisotropy => (format!("{}x", g.anisotropy), None),
        Setting::Vegetation => (
            shared.tr(&format!("vegetation-{}", g.vegetation.id())),
            None,
        ),
        Setting::Particles => (shared.tr(&format!("particles-{}", g.particles.id())), None),
        Setting::HeldLight => (
            shared.tr(&format!("held-light-{}", g.held_light.id())),
            None,
        ),
        Setting::MapPreview => (
            shared.tr(&format!("map-preview-{}", g.map_preview.id())),
            None,
        ),
        Setting::MeshThreads => (threads_label(shared, g.worker_threads), None),
        Setting::WorldThreads => (threads_label(shared, g.generation_threads), None),
        Setting::MasterVolume
        | Setting::BlocksVolume
        | Setting::AmbientVolume
        | Setting::MusicVolume => {
            let sound = &s.sound;
            let volume = match setting {
                Setting::BlocksVolume => sound.blocks,
                Setting::AmbientVolume => sound.ambient,
                Setting::MusicVolume => sound.music,
                _ => sound.master,
            };
            (format!("{volume} %"), gauge(volume, VOLUME))
        }
        Setting::MusicFrequency => (
            shared.tr(&format!("music-{}", s.sound.music_frequency.id())),
            None,
        ),
        Setting::Subtitles => (on_off(shared, s.sound.subtitles), None),
        Setting::SpatialAudio => (
            shared.tr(&format!("spatial-{}", s.sound.spatial.id())),
            None,
        ),
        Setting::Language => (shared.tr("language-name"), None),
        Setting::Scale if i.scale == 0 => (shared.tr("ui-scale-auto"), None),
        Setting::Scale => (
            shared.tr_with("ui-scale-times", &[("scale", i.scale.to_string())]),
            None,
        ),
        Setting::Font => (
            shared.tr(match i.font {
                FontChoice::Pixel => "font-pixel",
                FontChoice::Readable => "font-readable",
            }),
            None,
        ),
        Setting::ColorFilter => (
            shared.tr(match i.color_filter {
                ColorFilter::None => "filter-none",
                ColorFilter::Protanopia => "filter-protanopia",
                ColorFilter::Deuteranopia => "filter-deuteranopia",
                ColorFilter::Tritanopia => "filter-tritanopia",
            }),
            None,
        ),
        Setting::View => (shared.tr(&format!("view-{}", i.view.id())), None),
        Setting::CameraDistance => (
            i.camera_distance.to_string(),
            gauge(i.camera_distance, CAMERA_DISTANCE),
        ),
        Setting::ViewBobbing => (on_off(shared, i.view_bobbing), None),
        Setting::ReduceCamera => (on_off(shared, i.reduce_camera_effects), None),
        Setting::HurtShake if i.hurt_shake == 0 => (shared.tr("ui-off"), None),
        Setting::HurtShake => (
            shared.tr_with("ui-percent", &[("value", i.hurt_shake.to_string())]),
            None,
        ),
        Setting::HurtFlash => (on_off(shared, i.hurt_flash), None),
        Setting::TemperatureEdges => (on_off(shared, i.temperature_edges), None),
        Setting::ShowMana => (on_off(shared, i.show_empty_mana), None),
        Setting::HeadingStrip => (on_off(shared, i.heading_strip), None),
        Setting::Coordinates => (on_off(shared, i.show_coordinates), None),
        Setting::AdvancementToasts => (on_off(shared, i.advancement_toasts), None),
        Setting::PauseInMenus => (on_off(shared, i.pause_in_menus), None),
        Setting::BlockName => (on_off(shared, c.show_block_name), None),
        Setting::AttackIndicator => (on_off(shared, c.attack_indicator), None),
        Setting::ReachPreview => (on_off(shared, c.reach_preview), None),
        Setting::EditHud | Setting::ResetKeys => (String::new(), None),
        Setting::MouseSensitivity => (
            format!("{} %", c.mouse_sensitivity),
            gauge(c.mouse_sensitivity, SENSITIVITY),
        ),
        Setting::StickSensitivity => (
            format!("{} %", c.stick_sensitivity),
            gauge(c.stick_sensitivity, SENSITIVITY),
        ),
        Setting::InvertY => (on_off(shared, c.invert_y), None),
        Setting::DeadZone => (format!("{} %", c.dead_zone), gauge(c.dead_zone, DEAD_ZONE)),
        Setting::AutoJump => (on_off(shared, c.auto_jump), None),
        Setting::StepUp => (on_off(shared, c.step_up), None),
        Setting::CheckUpdates => (on_off(shared, game.check_updates), None),
        Setting::Autosave if game.autosave_minutes == 0 => (shared.tr("ui-off"), None),
        Setting::Autosave => (
            shared.tr_with(
                "ui-play-time-minutes",
                &[("minutes", game.autosave_minutes.to_string())],
            ),
            None,
        ),
        Setting::Backups => (
            game.backups_kept.to_string(),
            gauge(game.backups_kept, BACKUPS),
        ),
        Setting::IdleUnfocused => (on_off(shared, game.idle_when_unfocused), None),
    }
}

pub fn step_setting(setting: Setting, s: &mut Settings, step: i32) {
    match range_slot(setting, s) {
        Some(slot) => slot.step(step),
        None => step_choice(setting, s, step),
    }
    after_change(setting, s);
}

/// The pointer at `fraction` of a range setting's gauge: the nearest step.
pub fn set_setting_fraction(setting: Setting, s: &mut Settings, fraction: f32) {
    if let Some(slot) = range_slot(setting, s) {
        slot.set_fraction(fraction);
        after_change(setting, s);
    }
}

fn after_change(setting: Setting, s: &mut Settings) {
    // Brightness is a taste and the API a matter of drivers: every preset keeps them.
    let kept = matches!(
        setting,
        Setting::Preset | Setting::Brightness | Setting::Api
    );
    let graphics_changed = !kept && GRAPHICS.contains(&setting);
    if graphics_changed {
        s.preset = None;
    }
}

/// Settings that are not ranges: toggles and lists of choices.
fn step_choice(setting: Setting, s: &mut Settings, step: i32) {
    let cores = default_worker_threads() + 2;
    let (g, i, c, game) = (
        &mut s.graphics,
        &mut s.interface,
        &mut s.controls,
        &mut s.game,
    );
    match setting {
        Setting::Preset => {
            let next = cycle(&Preset::ALL, s.preset.unwrap_or(Preset::High), step);
            s.apply_preset(next);
        }
        Setting::FpsLimit => g.fps_limit = cycle(&FPS_LIMITS, g.fps_limit, step),
        Setting::Vsync => g.vsync = !g.vsync,
        Setting::Api => g.api = cycle(GraphicsApi::available(), g.api, step),
        Setting::AmbientOcclusion => g.ambient_occlusion = !g.ambient_occlusion,
        Setting::Lighting => g.lighting = cycle(&Lighting::ALL, g.lighting, step),
        Setting::SmoothLighting => g.smooth_lighting = !g.smooth_lighting,
        Setting::Fog => g.fog = !g.fog,
        Setting::AnimatedTextures => g.animated_textures = !g.animated_textures,
        Setting::TextureVariants => g.texture_variants = !g.texture_variants,
        Setting::Stars => g.stars = !g.stars,
        Setting::Clouds => g.clouds = cycle(&CloudMode::ALL, g.clouds, step),
        Setting::Mipmaps => g.mipmaps = !g.mipmaps,
        Setting::MaxTextureSize => {
            g.max_texture_size = cycle(&TEXTURE_SIZES, g.max_texture_size, step);
        }
        Setting::Anisotropy => g.anisotropy = cycle(&ANISOTROPY, g.anisotropy, step),
        Setting::Vegetation => g.vegetation = cycle(&Vegetation::ALL, g.vegetation, step),
        Setting::Particles => g.particles = cycle(&ParticleMode::ALL, g.particles, step),
        Setting::AnimationQuality => {
            g.animation_quality = cycle(&AnimationQuality::ALL, g.animation_quality, step);
        }
        Setting::HeldLight => g.held_light = cycle(&HeldLightMode::ALL, g.held_light, step),
        Setting::MapPreview => g.map_preview = cycle(&MapPreview::ALL, g.map_preview, step),
        Setting::MeshThreads => g.worker_threads = cycle_threads(g.worker_threads, cores, step),
        Setting::WorldThreads => {
            g.generation_threads = cycle_threads(g.generation_threads, cores, step)
        }
        Setting::MusicFrequency => {
            s.sound.music_frequency = cycle(&MusicFrequency::ALL, s.sound.music_frequency, step);
        }
        Setting::Subtitles => s.sound.subtitles = !s.sound.subtitles,
        Setting::SpatialAudio => {
            s.sound.spatial = cycle(&SpatialAudio::ALL, s.sound.spatial, step);
            s.preset = None;
        }
        Setting::Language => i.cycle_language(),
        Setting::Font => {
            i.font = match i.font {
                FontChoice::Pixel => FontChoice::Readable,
                FontChoice::Readable => FontChoice::Pixel,
            }
        }
        Setting::ColorFilter => i.color_filter = cycle(&ColorFilter::ALL, i.color_filter, step),
        Setting::View => i.view = cycle(&ViewMode::ALL, i.view, step),
        Setting::ViewBobbing => i.view_bobbing = !i.view_bobbing,
        Setting::ReduceCamera => i.reduce_camera_effects = !i.reduce_camera_effects,
        Setting::HurtShake => i.hurt_shake = cycle(&HURT_SHAKES, i.hurt_shake, step),
        Setting::HurtFlash => i.hurt_flash = !i.hurt_flash,
        Setting::TemperatureEdges => i.temperature_edges = !i.temperature_edges,
        Setting::ShowMana => i.show_empty_mana = !i.show_empty_mana,
        Setting::HeadingStrip => i.heading_strip = !i.heading_strip,
        Setting::Coordinates => i.show_coordinates = !i.show_coordinates,
        Setting::AdvancementToasts => i.advancement_toasts = !i.advancement_toasts,
        Setting::PauseInMenus => i.pause_in_menus = !i.pause_in_menus,
        Setting::BlockName => c.show_block_name = !c.show_block_name,
        Setting::AttackIndicator => c.attack_indicator = !c.attack_indicator,
        Setting::ReachPreview => c.reach_preview = !c.reach_preview,
        Setting::InvertY => c.invert_y = !c.invert_y,
        Setting::AutoJump => c.auto_jump = !c.auto_jump,
        Setting::StepUp => c.step_up = !c.step_up,
        Setting::CheckUpdates => game.check_updates = !game.check_updates,
        Setting::Autosave => game.autosave_minutes = cycle(&AUTOSAVE, game.autosave_minutes, step),
        Setting::IdleUnfocused => game.idle_when_unfocused = !game.idle_when_unfocused,
        // Ranges go through `range_slot`.
        _ => {}
    }
}

#[cfg(test)]
mod tests;
