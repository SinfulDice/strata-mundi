use super::*;
use crate::settings::Settings;

#[test]
fn a_ds_saved_before_the_held_light_gets_a_reduced_one() {
    let dir = std::env::temp_dir().join(format!("strata-held-{}", std::process::id()));
    let path = dir.join("settings.toml");
    std::fs::create_dir_all(&dir).unwrap();
    std::fs::write(&path, "preset = \"ds\"\n[graphics]\nfov = 80\n").unwrap();
    let held = Settings::load(&path).0.graphics.held_light;
    std::fs::remove_dir_all(&dir).ok();
    assert_eq!(held, crate::held_light::HeldLightMode::Reduced);
}

#[test]
fn a_ds_configured_before_the_creature_limit_gets_its_own() {
    // As it was written, customised or not, then without `base_preset` (v0.3).
    let mut old = toml::Table::try_from(GraphicsSettings::for_preset(Preset::Ds)).unwrap();
    old.remove("creature_limit");
    old.insert("fov".into(), 80.into());
    for first in ["preset = \"ds\"", "base_preset = \"ds\"", ""] {
        let mut file: toml::Table = toml::from_str(first).unwrap();
        file.insert("graphics".into(), old.clone().into());
        let path = saved("creatures", &file.to_string());
        let graphics = Settings::load(&path).0.graphics;
        assert_eq!((graphics.creature_limit, graphics.fov), (40, 80), "{first}");
        std::fs::remove_dir_all(path.parent().unwrap()).unwrap();
    }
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
    assert_eq!(Settings::load(&path).0, settings);
    std::fs::write(&path, "[graphics]\nfov = \"wide\"\n").unwrap();
    assert_eq!(
        Settings::load(&path).0,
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
        assert_eq!(Settings::load(&path).0, settings, "{bad}");
    }
    let mut saved: toml::Table = toml::from_str(&good).unwrap();
    let graphics: toml::Table = toml::from_str("[graphics]\nfov = \"wide\"").unwrap();
    saved.extend(graphics);
    std::fs::write(&path, saved.to_string()).unwrap();
    assert_eq!(Settings::load(&path).0, settings, "those of its preset");
    std::fs::remove_dir_all(dir).unwrap();
}

/// A folder of its own holding `text` as the settings.
fn saved(name: &str, text: &str) -> std::path::PathBuf {
    let dir = std::env::temp_dir().join(format!("strata-{name}-{}", std::process::id()));
    std::fs::remove_dir_all(&dir).ok();
    std::fs::create_dir_all(&dir).unwrap();
    let path = dir.join("settings.toml");
    std::fs::write(&path, text).unwrap();
    path
}

#[test]
fn what_cannot_be_read_is_kept_aside_once() {
    let first = "base_preset = \"ds\"\n[controls]\ninvert_y = \"maybe\"\n";
    let path = saved("aside", first);
    let kept = Settings::load(&path).1.unwrap();
    assert_eq!(std::fs::read_to_string(&kept).unwrap(), first);
    assert_eq!(Settings::load(&path).1, Some(kept.clone()), "the same copy");

    let second = "base_preset = \"ds\"\n[controls\n";
    std::fs::write(&path, second).unwrap();
    let (settings, other) = Settings::load(&path);
    let other = other.unwrap();
    assert_ne!(other, kept);
    assert_eq!(std::fs::read_to_string(&kept).unwrap(), first);
    assert_eq!(std::fs::read_to_string(&other).unwrap(), second);
    assert_eq!(
        settings.graphics,
        GraphicsSettings::for_preset(Preset::Ds),
        "a file cut short"
    );

    settings.save(&path);
    assert_eq!(Settings::load(&path), (settings, None));
    std::fs::write(&path, [0xff, 0xfe]).unwrap();
    assert!(Settings::load(&path).1.is_some(), "not even text");
    std::fs::remove_file(&path).unwrap();
    assert_eq!(Settings::load(&path), (Settings::default(), None));
    std::fs::remove_dir_all(path.parent().unwrap()).unwrap();
}

#[test]
fn customised_settings_remember_their_preset() {
    let path = saved("custom", "");
    let mut settings = Settings::default();
    settings.apply_preset(Preset::Ds);
    settings.graphics.fov = 80;
    settings.preset = None;
    settings.save(&path);
    assert_eq!(Settings::load(&path), (settings.clone(), None));

    let mut table: toml::Table = toml::from_str(&toml::to_string(&settings).unwrap()).unwrap();
    let graphics = table["graphics"].as_table_mut().unwrap();
    graphics.insert("fov".into(), "wide".into());
    std::fs::write(&path, table.to_string()).unwrap();
    let ds = GraphicsSettings::for_preset(Preset::Ds);
    assert_eq!(Settings::load(&path).0.graphics, ds);

    // Before `base_preset`, a customised DS was written without a preset, then as High.
    table.remove("base_preset");
    for old in [None, Some("high")] {
        if let Some(old) = old {
            table.insert("preset".into(), old.into());
        }
        std::fs::write(&path, table.to_string()).unwrap();
        let (loaded, _) = Settings::load(&path);
        assert_eq!(
            (loaded.base_preset, loaded.graphics),
            (Preset::Ds, ds.clone())
        );
    }
    std::fs::remove_dir_all(path.parent().unwrap()).unwrap();
}

#[test]
fn what_a_file_does_not_say_is_that_of_its_preset() {
    let ds = GraphicsSettings::for_preset(Preset::Ds);
    let table = toml::Table::try_from(&ds).unwrap();
    for name in table.keys() {
        let mut graphics = table.clone();
        graphics.remove(name);
        graphics.insert("fov".into(), 80.into());
        let mut file = toml::Table::from_iter([("base_preset".into(), "ds".into())]);
        file.insert("graphics".into(), graphics.into());
        let path = saved("absent", &file.to_string());
        let loaded = Settings::load(&path).0.graphics;
        let expected = GraphicsSettings {
            fov: loaded.fov,
            ..ds.clone()
        };
        assert_eq!(loaded, expected, "{name}");
        std::fs::remove_dir_all(path.parent().unwrap()).unwrap();
    }
}
