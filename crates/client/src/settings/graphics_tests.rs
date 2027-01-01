#![allow(clippy::unwrap_used)]

use super::*;

#[test]
fn preset_ids_round_trip() {
    for preset in Preset::ALL {
        assert_eq!(preset.id().parse::<Preset>(), Ok(preset));
    }
    assert!("potato".parse::<Preset>().is_err());
}

#[test]
fn the_ds_preset_is_light() {
    let ds = GraphicsSettings::for_preset(Preset::Ds);
    assert_eq!((ds.fps_limit, ds.meshing_threads()), (30, 1));
    assert!(ds.render_distance < GraphicsSettings::for_preset(Preset::Ultra).render_distance);
    assert_eq!(ds.vegetation, Vegetation::Reduced);
    assert_eq!(ds.clouds, CloudMode::Flat);
    assert_eq!(ds.particles, ParticleMode::Reduced);
    assert!(ds.item_distance < GraphicsSettings::for_preset(Preset::Ultra).item_distance);
    assert!((1..16).contains(&ds.sign_distance));
    assert_eq!(ds.sign_count, 16);
    assert_eq!(ds.head_count, 64);
    assert_eq!(ds.animation_quality, AnimationQuality::Reduced);
    // What is seen is never asleep.
    for preset in Preset::ALL {
        let graphics = GraphicsSettings::for_preset(preset);
        assert!(graphics.creature_distance <= 2 * graphics.creature_activity);
    }
    assert!(ds.creature_distance < GraphicsSettings::for_preset(Preset::High).creature_distance);
    assert_eq!(ds.map_preview, MapPreview::Coarse);
    let very_low = GraphicsSettings::for_preset(Preset::VeryLow);
    assert_eq!(very_low.particles, ParticleMode::Off);
    assert_eq!(very_low.sign_distance, 0);
}

#[test]
fn cloud_presets_go_from_none_to_volumes() {
    let clouds = |preset| GraphicsSettings::for_preset(preset).clouds;
    assert_eq!(clouds(Preset::VeryLow), CloudMode::Off);
    assert_eq!(clouds(Preset::Low), CloudMode::Flat);
    assert_eq!(clouds(Preset::High), CloudMode::Full);
    assert_eq!(clouds(Preset::Ultra), CloudMode::Full);
    let file: GraphicsSettings = toml::from_str("clouds = \"flat\"").unwrap();
    assert_eq!(file.clouds, CloudMode::Flat);
}

#[test]
fn the_lighting_thread_counts_among_the_worker_threads() {
    let mut graphics = GraphicsSettings {
        worker_threads: 3,
        ..GraphicsSettings::default()
    };
    assert_eq!(graphics.meshing_threads(), 2);
    graphics.lighting = Lighting::Flat;
    assert_eq!(graphics.meshing_threads(), 3);
    graphics.worker_threads = 1;
    graphics.lighting = Lighting::Full;
    assert_eq!(graphics.meshing_threads(), 1);
}

#[test]
fn the_ds_makes_fewer_creatures_appear() {
    let most = |preset| GraphicsSettings::for_preset(preset).creature_limit;
    assert_eq!((most(Preset::Ds), most(Preset::Ultra)), (40, 100));
    for preset in Preset::ALL {
        assert!((1..=100).contains(&most(preset)), "{preset}");
    }
    let mut file: GraphicsSettings = toml::from_str("creature_limit = 9000").unwrap();
    file.sanitize();
    assert_eq!(file.creature_limit, CREATURE_LIMIT.1);
}
