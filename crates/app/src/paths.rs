use std::path::{Path, PathBuf};
use strata_core::vfs::{self, EmbeddedFile, Layer, Vfs};

mod embedded {
    use strata_core::vfs::EmbeddedFile;
    include!(concat!(env!("OUT_DIR"), "/assets.rs"));
}

/// Mounts the game files and returns their root: the `packs/` folder beside the executable
/// first (mods, file by file), then `assets/` on the disk if found (development, installs
/// with the folder), otherwise the files built into the executable.
pub fn mount_assets() -> Option<PathBuf> {
    let beside_exe = exe_dir();
    let mods = beside_exe
        .map(|dir| dir.join("packs"))
        .filter(|dir| dir.is_dir());
    let layers = layers(mods, assets_dir(), embedded::FILES)?;
    for layer in &layers {
        match layer {
            Layer::Disk { dir, .. } => tracing::info!(dir = %dir.display(), "game files"),
            Layer::Embedded(files) => tracing::info!(files = files.len(), "built-in game files"),
        }
    }
    Some(vfs::mount("assets", Vfs::new(layers)))
}

/// `None` when there is nothing to play with (no folder and a build without embedded files).
fn layers(
    mods: Option<PathBuf>,
    disk: Option<PathBuf>,
    embedded: &'static [EmbeddedFile],
) -> Option<Vec<Layer>> {
    // A disk folder replaces the built-in files rather than merging, so a file deleted while
    // developing does not come back from the build.
    let base = match disk {
        Some(dir) => Layer::disk(dir),
        None if !embedded.is_empty() => Layer::Embedded(embedded),
        None => return None,
    };
    let mods = mods.map(|dir| Layer::disk_at("packs", dir));
    Some(mods.into_iter().chain([base]).collect())
}

fn exe_dir() -> Option<PathBuf> {
    let exe = std::env::current_exe().ok()?;
    exe.parent().map(Path::to_path_buf)
}

/// The `assets/` folder on the disk, if one should replace the built-in files.
fn assets_dir() -> Option<PathBuf> {
    let beside_exe = exe_dir().map(|dir| dir.join("assets"));
    if cfg!(embedded_assets) {
        return beside_exe.filter(|dir| dir.is_dir() && matches_this_version(dir));
    }
    [
        beside_exe,
        Some(PathBuf::from("assets")),
        workspace_assets(),
    ]
    .into_iter()
    .flatten()
    .find(|dir| dir.is_dir())
}

/// A folder left by an older install must not hide the files of a newer executable: with
/// built-in files, `assets/` beside the executable needs a `version.txt` naming this version.
fn matches_this_version(dir: &Path) -> bool {
    let found = std::fs::read_to_string(dir.join(VERSION_FILE)).unwrap_or_default();
    let matches = found.trim() == env!("CARGO_PKG_VERSION");
    if !matches {
        tracing::warn!(
            dir = %dir.display(),
            found = found.trim(),
            "assets folder ignored (not for this version): built-in game files used"
        );
    }
    matches
}

const VERSION_FILE: &str = "version.txt";

/// `cargo run` from anywhere, in debug builds that read the disk.
#[cfg(debug_assertions)]
fn workspace_assets() -> Option<PathBuf> {
    Some(Path::new(env!("CARGO_MANIFEST_DIR")).join("../../assets"))
}

#[cfg(not(debug_assertions))]
fn workspace_assets() -> Option<PathBuf> {
    None
}

/// Saves, backups and settings: `--data-dir`, or the system's data folder
/// (`~/.local/share/strata-mundi` on Linux, `%APPDATA%\\strata-mundi` on Windows).
pub fn data_dir(chosen: Option<PathBuf>) -> PathBuf {
    chosen
        .or_else(|| dirs::data_dir().map(|dir| dir.join("strata-mundi")))
        .unwrap_or_else(|| PathBuf::from("data"))
}

#[cfg(test)]
#[path = "paths_tests.rs"]
mod tests;
