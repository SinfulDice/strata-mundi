//! A short mark of the packs the tables were made from, to notice when they are stale.

use std::path::{Path, PathBuf};

/// The command that brings the tables up to date.
pub const REFRESH: &str = "cargo run --release -p balance -- export";
/// Folders of a pack that change no number: a new texture or text leaves the tables alone.
const COSMETIC: [&str; 11] = [
    "ambiences",
    "cinematics",
    "fonts",
    "lang",
    "models",
    "music",
    "particles",
    "skies",
    "sound_sets",
    "sounds",
    "textures",
];

/// FNV-1a over the path and text of every file that counts, in a stable order. Line ends
/// are read as `\n`: the same mark on every system.
pub fn of(assets: &Path) -> std::io::Result<String> {
    let packs = assets.join("packs");
    let mut files = Vec::new();
    list(&packs, &mut files)?;
    let mut hash = 0xcbf2_9ce4_8422_2325_u64;
    let mut add = |bytes: &mut dyn Iterator<Item = u8>| {
        for byte in bytes {
            hash = (hash ^ u64::from(byte)).wrapping_mul(0x0100_0000_01b3);
        }
    };
    let mut named: Vec<(String, PathBuf)> = (files.into_iter())
        .map(|file| {
            let name = file.strip_prefix(&packs).unwrap_or(&file);
            let parts = name.components().map(|c| c.as_os_str().to_string_lossy());
            (parts.collect::<Vec<_>>().join("/"), file)
        })
        .collect();
    named.sort();
    for (name, file) in named {
        add(&mut name.bytes());
        add(&mut std::fs::read(file)?.into_iter().filter(|&b| b != b'\r'));
    }
    Ok(format!("{hash:016x}"))
}

fn list(dir: &Path, files: &mut Vec<PathBuf>) -> std::io::Result<()> {
    for entry in std::fs::read_dir(dir)? {
        let path = entry?.path();
        let name = path.file_name().unwrap_or_default().to_string_lossy();
        if path.is_dir() {
            if !COSMETIC.contains(&&*name) {
                list(&path, files)?;
            }
        } else if name.ends_with(".ron") {
            files.push(path);
        }
    }
    Ok(())
}
