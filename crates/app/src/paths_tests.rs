#![allow(clippy::unwrap_used)]

use super::*;
#[cfg(embedded_assets)]
use strata_client::ui::UiAssets;
#[cfg(embedded_assets)]
use strata_core::content::Content;
use strata_core::pack::PackSet;

fn workspace_assets_dir() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../../assets")
}

#[cfg(embedded_assets)]
fn load(root: &Path) -> (Content, bool, usize) {
    let mut errors = Vec::new();
    let packs = PackSet::discover(&root.join("packs"), &mut errors);
    let (content, more) = Content::load(&packs, &PackSet::default());
    errors.extend(more);
    let ui = UiAssets::load(&root.join("ui"), &packs, &mut errors).is_some();
    (content, ui, errors.len())
}

#[cfg(embedded_assets)]
#[test]
fn every_asset_is_built_in() {
    let on_disk = walk(&workspace_assets_dir());
    let built_in: Vec<&str> = embedded::FILES.iter().map(|file| file.path).collect();
    assert_eq!(built_in.len(), on_disk);
    assert!(built_in.windows(2).all(|pair| pair[0] < pair[1]), "sorted");
    assert!(built_in.contains(&"packs/strata/pack.ron"));
}

#[cfg(embedded_assets)]
fn walk(dir: &Path) -> usize {
    std::fs::read_dir(dir)
        .unwrap()
        .flatten()
        .filter(|entry| !entry.file_name().to_string_lossy().starts_with('.'))
        .map(|entry| {
            let path = entry.path();
            if path.is_dir() { walk(&path) } else { 1 }
        })
        .sum()
}

#[cfg(embedded_assets)]
#[test]
fn the_base_pack_loads_from_the_built_in_files_like_from_the_disk() {
    let built_in = vfs::mount(
        "test-built-in",
        Vfs::new(vec![Layer::Embedded(embedded::FILES)]),
    );
    let (from_exe, ui, problems) = load(&built_in);
    let (from_disk, disk_ui, disk_problems) = load(&workspace_assets_dir());
    assert!(ui && disk_ui);
    assert_eq!(problems, disk_problems);
    assert_eq!(from_exe.blocks.len(), from_disk.blocks.len());
    assert_eq!(from_exe.items.len(), from_disk.items.len());
    assert_eq!(
        from_exe.textures.images.len(),
        from_disk.textures.images.len()
    );
    assert!(from_exe.blocks.len() > 10);
    let scene = built_in.join("scenes/preview.ron");
    assert!(vfs::is_file(&scene));
}

#[cfg(embedded_assets)]
#[test]
fn a_mods_folder_overrides_one_built_in_file() {
    let mods = std::env::temp_dir().join(format!("strata-mods-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&mods);
    let manifest = mods.join("strata/pack.ron");
    std::fs::create_dir_all(manifest.parent().unwrap()).unwrap();
    let text = "(namespace: \"strata\", description: \"modded\")";
    std::fs::write(&manifest, text).unwrap();
    let layers = layers(Some(mods.clone()), None, embedded::FILES).unwrap();
    let root = vfs::mount("test-mods-override", Vfs::new(layers));
    let mut errors = Vec::new();
    let packs = PackSet::discover(&root.join("packs"), &mut errors);
    assert!(errors.is_empty(), "{errors:?}");
    assert_eq!(packs.packs().len(), 1);
    assert_eq!(packs.packs()[0].manifest.description, "modded");
    let lang = vfs::read(&root.join("packs/strata/lang/fr")).is_err();
    assert!(lang && vfs::is_dir(&root.join("packs/strata/lang/fr")));
    std::fs::remove_dir_all(mods).unwrap();
}

#[test]
fn a_disk_folder_replaces_the_built_in_files() {
    let layers = layers(None, Some(workspace_assets_dir()), embedded::FILES).unwrap();
    assert!(matches!(layers.as_slice(), [Layer::Disk { .. }]));
    assert!(layers_without_files().is_none());
}

fn layers_without_files() -> Option<Vec<Layer>> {
    layers(None, None, &[])
}

#[test]
fn a_mods_folder_is_searched_before_the_disk_folder() {
    let mods = std::env::temp_dir().join(format!("strata-mods-disk-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&mods);
    let manifest = mods.join("strata/pack.ron");
    std::fs::create_dir_all(manifest.parent().unwrap()).unwrap();
    std::fs::write(
        &manifest,
        "(namespace: \"strata\", description: \"modded\")",
    )
    .unwrap();
    let layers = layers(Some(mods.clone()), Some(workspace_assets_dir()), &[]).unwrap();
    let root = vfs::mount("test-mods-disk", Vfs::new(layers));
    let mut errors = Vec::new();
    let packs = PackSet::discover(&root.join("packs"), &mut errors);
    assert_eq!(packs.packs()[0].manifest.description, "modded");
    assert!(errors.is_empty(), "{errors:?}");
    assert!(vfs::is_file(&root.join("packs/strata/lang/fr/blocks.ftl")));
    std::fs::remove_dir_all(mods).unwrap();
}

#[test]
fn an_assets_folder_of_another_version_is_ignored() {
    let dir = std::env::temp_dir().join(format!("strata-version-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    assert!(!matches_this_version(&dir));
    std::fs::write(dir.join(VERSION_FILE), "0.0.1\n").unwrap();
    assert!(!matches_this_version(&dir));
    std::fs::write(dir.join(VERSION_FILE), env!("CARGO_PKG_VERSION")).unwrap();
    assert!(matches_this_version(&dir));
    std::fs::remove_dir_all(dir).unwrap();
}
