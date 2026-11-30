//! Builds `assets/` into the executable: a table of `include_bytes!`, sorted by path, read
//! in place by `strata_core::vfs` without copies. Needs the feature `embedded-assets`
//! (default); debug builds read the disk and only embed with `STRATA_EMBED_ASSETS=1`.
//! Sets `cfg(embedded_assets)` when the table is filled.

use std::fmt::Write as _;
use std::path::{Path, PathBuf};

fn main() {
    println!("cargo::rustc-check-cfg=cfg(embedded_assets)");
    println!("cargo::rerun-if-env-changed=STRATA_EMBED_ASSETS");
    let featured = std::env::var_os("CARGO_FEATURE_EMBEDDED_ASSETS").is_some();
    let release = std::env::var("PROFILE").is_ok_and(|profile| profile == "release");
    let asked = std::env::var("STRATA_EMBED_ASSETS").is_ok_and(|value| value == "1");
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../assets");
    let mut files = Vec::new();
    if featured && (release || asked) {
        println!("cargo::rerun-if-changed={}", root.display());
        let root = root.canonicalize().unwrap_or(root);
        collect(&root, &root, &mut files);
        println!("cargo::rustc-cfg=embedded_assets");
    } else {
        println!("cargo::rerun-if-changed=build.rs");
    }
    files.sort();
    let mut table = String::from("pub static FILES: &[EmbeddedFile] = &[\n");
    for (path, file) in &files {
        let file = file.display().to_string();
        let _ = writeln!(
            table,
            "    EmbeddedFile {{ path: {path:?}, bytes: include_bytes!({file:?}) }},"
        );
    }
    table.push_str("];\n");
    #[allow(clippy::expect_used)]
    let out = PathBuf::from(std::env::var_os("OUT_DIR").expect("cargo sets OUT_DIR"));
    let out = out.join("assets.rs");
    if let Err(error) = std::fs::write(&out, table) {
        panic!("cannot write {}: {error}", out.display());
    }
}

/// Regular files only: hidden entries (`.git`…) and symbolic links are left out.
fn collect(root: &Path, dir: &Path, files: &mut Vec<(String, PathBuf)>) {
    let Ok(entries) = std::fs::read_dir(dir) else {
        return;
    };
    for entry in entries.flatten() {
        if entry.file_name().to_string_lossy().starts_with('.') {
            continue;
        }
        let Ok(kind) = entry.file_type() else {
            continue;
        };
        let path = entry.path();
        if kind.is_dir() {
            collect(root, &path, files);
        } else if kind.is_file()
            && let Some(relative) = relative(root, &path)
        {
            files.push((relative, path));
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
