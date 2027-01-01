//! Every setting of the options screen: how its value reads and how a step changes it.

use super::super::menu::Shared;
use crate::settings::{
    AUTO_THREADS, BIOME_BLEND, BRIGHTNESS, CAMERA_DISTANCE, CREATURE_ACTIVITY, CREATURE_DISTANCE,
    CREATURE_LIMIT, ColorFilter, DEAD_ZONE, FOV, FontChoice, HEAD_COUNT, ITEM_DISTANCE,
    RENDER_DISTANCE, RENDER_SCALE, SENSITIVITY, SIGN_COUNT, SIGN_DISTANCE, Settings,
    VERTICAL_DISTANCE, VOLUME,
};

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
    DarkNights,
    Fog,
    AnimatedTextures,
    TextureVariants,
    BiomeBlend,
    CreatureDistance,
    CreatureActivity,
    CreatureLimit,
    AnimationQuality,
    WornEquipment,
    ItemDistance,
    SignDistance,
    SignCount,
    HeadCount,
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
    ShowCompanions,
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

pub(super) const BACKUPS: (u32, u32) = (0, 10);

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
        Setting::CreatureActivity => (
            g.creature_activity.to_string(),
            gauge(g.creature_activity, CREATURE_ACTIVITY),
        ),
        Setting::CreatureLimit => (
            g.creature_limit.to_string(),
            gauge(g.creature_limit, CREATURE_LIMIT),
        ),
        Setting::AnimationQuality => (
            shared.tr(&format!("animation-quality-{}", g.animation_quality.id())),
            None,
        ),
        Setting::WornEquipment => (on_off(shared, g.worn_equipment), None),
        Setting::ItemDistance => (
            g.item_distance.to_string(),
            gauge(g.item_distance, ITEM_DISTANCE),
        ),
        Setting::SignDistance if g.sign_distance == 0 => (shared.tr("ui-off"), None),
        Setting::SignDistance => (
            g.sign_distance.to_string(),
            gauge(g.sign_distance, SIGN_DISTANCE),
        ),
        Setting::DarkNights => (on_off(shared, g.dark_nights), None),
        Setting::Stars => (on_off(shared, g.stars), None),
        Setting::Clouds => (shared.tr(&format!("clouds-{}", g.clouds.id())), None),
        Setting::Mipmaps => (on_off(shared, g.mipmaps), None),
        Setting::HeadCount if g.head_count == 0 => (shared.tr("ui-off"), None),
        Setting::HeadCount => (g.head_count.to_string(), gauge(g.head_count, HEAD_COUNT)),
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
        Setting::ShowCompanions => (on_off(shared, i.show_companions), None),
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
