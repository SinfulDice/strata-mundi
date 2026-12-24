//! Reading the settings back: one mistake costs its section only, and the file it was in
//! is kept aside before anything is written over it.

use super::{GraphicsSettings, Preset, Settings};
use std::io::ErrorKind;
use std::path::{Path, PathBuf};
use strata_core::files::write_atomic;

impl Settings {
    /// The settings, and where the file was copied if part of it could not be read.
    pub fn load(path: &Path) -> (Self, Option<PathBuf>) {
        let bytes = match std::fs::read(path) {
            Ok(bytes) => bytes,
            Err(error) => {
                if error.kind() != ErrorKind::NotFound {
                    tracing::warn!(path = %path.display(), %error, "settings not read");
                }
                return (Self::default(), None);
            }
        };
        let text = String::from_utf8_lossy(&bytes);
        let (saved, whole) = match toml::from_str::<toml::Table>(&text) {
            Ok(saved) => (saved, true),
            Err(error) => {
                tracing::warn!(path = %path.display(), %error, "settings not readable");
                (first_lines(&text), false)
            }
        };
        let (mut settings, sound) = Self::from_table(saved);
        settings.interface.sanitize();
        settings.graphics.sanitize();
        settings.controls.sanitize();
        settings.sound.sanitize();
        let kept = (!whole || !sound).then(|| keep_aside(path, &bytes));
        (settings, kept.flatten())
    }

    /// Without the sections that cannot be read, and whether there was none.
    fn from_table(mut saved: toml::Table) -> (Self, bool) {
        let sections = saved.len();
        let (preset, base_preset) = presets(&saved);
        let own = GraphicsSettings::for_preset(base_preset);
        // What the file does not say, an option newer than it, is as in its preset.
        if let Some(toml::Value::Table(graphics)) = saved.get_mut("graphics") {
            let mut whole = toml::Table::try_from(&own).unwrap_or_default();
            whole.extend(std::mem::take(graphics));
            *graphics = whole;
        }
        saved.retain(|name, value| {
            let alone = toml::Table::from_iter([(name.to_owned(), value.clone())]);
            let read = alone.try_into::<Self>();
            if let Err(error) = &read {
                tracing::warn!(section = name, %error, "settings back to their defaults");
            }
            read.is_ok()
        });
        let sound = saved.len() == sections;
        let has_graphics = saved.contains_key("graphics");
        let mut settings = saved.try_into::<Self>().unwrap_or_default();
        settings.base_preset = base_preset;
        settings.preset = preset;
        if !has_graphics {
            settings.preset = Some(base_preset);
            settings.graphics = own;
        }
        (settings, sound)
    }
}

/// The preset in use and the last one chosen. Files older than `base_preset` do not tell a
/// customised preset from High: the one most of the graphics agree with is taken.
fn presets(saved: &toml::Table) -> (Option<Preset>, Preset) {
    let named = |key: &str| saved.get(key)?.as_str()?.parse::<Preset>().ok();
    let preset = named("preset");
    if let Some(base) = named("base_preset") {
        return (preset, base);
    }
    if let Some(preset) = preset.filter(|preset| *preset != Preset::High) {
        return (Some(preset), preset);
    }
    let nearest = nearest(saved);
    (preset.filter(|preset| *preset == nearest), nearest)
}

fn nearest(saved: &toml::Table) -> Preset {
    let graphics = saved.get("graphics").and_then(toml::Value::as_table);
    let alike = |preset: Preset| {
        let own = toml::Table::try_from(GraphicsSettings::for_preset(preset)).unwrap_or_default();
        let saved = graphics.into_iter().flatten();
        saved
            .filter(|(key, value)| own.get(*key) == Some(*value))
            .count()
    };
    let mut best = (Preset::High, alike(Preset::High));
    for preset in Preset::ALL {
        let count = alike(preset);
        if count > best.1 {
            best = (preset, count);
        }
    }
    best.0
}

/// What comes before the first section, the presets among them, when the rest is broken.
fn first_lines(text: &str) -> toml::Table {
    let first: String = (text.lines())
        .take_while(|line| !line.trim_start().starts_with('['))
        .flat_map(|line| [line, "\n"])
        .collect();
    toml::from_str(&first).unwrap_or_default()
}

/// Copies the file next to itself, never over the copy of another one.
fn keep_aside(path: &Path, bytes: &[u8]) -> Option<PathBuf> {
    let mut number = 1;
    let copy = loop {
        let copy = match number {
            1 => path.with_extension("toml.bad"),
            _ => path.with_extension(format!("toml.bad{number}")),
        };
        match std::fs::read(&copy) {
            Ok(kept) if kept == bytes => return Some(copy),
            Err(error) if error.kind() == ErrorKind::NotFound => break copy,
            _ => number += 1,
        }
    };
    match write_atomic(&copy, bytes) {
        Ok(()) => Some(copy),
        Err(error) => {
            tracing::warn!(path = %copy.display(), %error, "settings not kept aside");
            None
        }
    }
}

#[cfg(test)]
#[path = "load_tests.rs"]
#[allow(clippy::unwrap_used)]
mod tests;
