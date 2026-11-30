//! Builds `assets/` into the executable (feature `embedded-assets`): a table of
//! `include_bytes!`, sorted by path, read in place by `strata_core::vfs` without copies.

use std::fmt::Write as _;
use std::path::{Path, PathBuf};

fn main() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../assets");
    println!("cargo:rerun-if-changed={}", root.display());
    let mut files = Vec::new();
    if std::env::var_os("CARGO_FEATURE_EMBEDDED_ASSETS").is_some() {
        collect(&root, &mut files);
    }
    let mut entries: Vec<(String, PathBuf)> = files
        .into_iter()
        .filter_map(|path| Some((relative(&root, &path)?, path)))
        .collect();
    entries.sort();
    let mut table = String::from("pub static FILES: &[EmbeddedFile] = &[\n");
    for (path, file) in &entries {
        let absolute = file.canonicalize().unwrap_or_else(|_| file.clone());
        let _ = writeln!(
            table,
            "    EmbeddedFile {{ path: {path:?}, bytes: include_bytes!({:?}) }},",
            absolute.display().to_string()
        );
    }
    table.push_str("];\n");
    let out = PathBuf::from(std::env::var_os("OUT_DIR").unwrap_or_default()).join("assets.rs");
    if let Err(error) = std::fs::write(&out, table) {
        panic!("cannot write {}: {error}", out.display());
    }
}

fn collect(dir: &Path, files: &mut Vec<PathBuf>) {
    let Ok(entries) = std::fs::read_dir(dir) else {
        return;
    };
    for entry in entries.flatten() {
        let path = entry.path();
        let hidden = entry.file_name().to_string_lossy().starts_with('.');
        if hidden {
            continue;
        }
        if path.is_dir() {
            collect(&path, files);
        } else if path.is_file() {
            files.push(path);
        }
    }
}

/// `packs/strata/pack.ron`, with `/` on every system.
fn relative(root: &Path, path: &Path) -> Option<String> {
    let parts: Option<Vec<&str>> = path
        .strip_prefix(root)
        .ok()?
        .components()
        .map(|part| part.as_os_str().to_str())
        .collect();
    Some(parts?.join("/"))
}
