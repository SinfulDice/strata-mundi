//! How a step, or a click on a gauge, changes each setting.

use super::ranges::{cycle, cycle_threads, range_slot};
use super::values::{GRAPHICS, Setting};
use crate::held_light::HeldLightMode;
use crate::settings::{
    ANISOTROPY, AnimationQuality, CloudMode, ColorFilter, FontChoice, GraphicsApi, Lighting,
    MapPreview, MusicFrequency, ParticleMode, Preset, Settings, SpatialAudio, Vegetation,
    default_worker_threads,
};
use crate::view_camera::ViewMode;

const FPS_LIMITS: [u32; 6] = [0, 30, 60, 120, 144, 240];
const TEXTURE_SIZES: [u32; 6] = [0, 16, 32, 64, 128, 256];
const AUTOSAVE: [u32; 7] = [0, 1, 2, 5, 10, 15, 30];
const HURT_SHAKES: [u32; 5] = [0, 25, 50, 75, 100];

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
    // Brightness and dark nights are a taste and the API a matter of drivers: every preset keeps them.
    let kept = matches!(
        setting,
        Setting::Preset | Setting::Brightness | Setting::DarkNights | Setting::Api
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
            let next = cycle(&Preset::ALL, s.preset.unwrap_or(s.base_preset), step);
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
        Setting::WornEquipment => g.worn_equipment = !g.worn_equipment,
        Setting::DarkNights => g.dark_nights = !g.dark_nights,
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
        Setting::ShowCompanions => i.show_companions = !i.show_companions,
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
