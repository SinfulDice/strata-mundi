#![allow(clippy::unwrap_used)]

use super::*;
use std::io::Read;

static BUILT_IN: [EmbeddedFile; 4] = [
    EmbeddedFile {
        path: "packs/base/blocks/stone.ron",
        bytes: b"built-in stone",
    },
    EmbeddedFile {
        path: "packs/base/lang/fr/main.ftl",
        bytes: b"hello = Bonjour",
    },
    EmbeddedFile {
        path: "packs/base/pack.ron",
        bytes: b"(namespace: \"base\")",
    },
    EmbeddedFile {
        path: "ui/theme.ron",
        bytes: b"()",
    },
];

fn temp(name: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("strata-vfs-{name}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    dir
}

fn write(path: &Path, text: &str) {
    std::fs::create_dir_all(path.parent().unwrap()).unwrap();
    std::fs::write(path, text).unwrap();
}

#[test]
fn built_in_files_are_borrowed_and_listed() {
    let vfs = Vfs::new(vec![Layer::Embedded(&BUILT_IN)]);
    let bytes = vfs.read(Path::new("packs/base/blocks/stone.ron")).unwrap();
    assert!(matches!(bytes, Cow::Borrowed(b"built-in stone")));
    assert_eq!(vfs.kind(Path::new("packs/base")), Some(Kind::Dir));
    assert_eq!(vfs.kind(Path::new("ui/theme.ron")), Some(Kind::File));
    assert_eq!(vfs.kind(Path::new("packs/bas")), None);
    assert_eq!(vfs.list(Path::new("")).unwrap(), ["packs", "ui"]);
    assert_eq!(
        vfs.list(Path::new("packs/base")).unwrap(),
        ["blocks", "lang", "pack.ron"]
    );
    assert!(vfs.list(Path::new("nothing")).is_err());
    assert!(vfs.read(Path::new("packs/../ui/theme.ron")).is_err());
}

#[test]
fn disk_and_built_in_sources_read_the_same() {
    let dir = temp("same");
    for file in &BUILT_IN {
        write(
            &dir.join(file.path),
            std::str::from_utf8(file.bytes).unwrap(),
        );
    }
    let disk = Vfs::new(vec![Layer::disk(&dir)]);
    let built_in = Vfs::new(vec![Layer::Embedded(&BUILT_IN)]);
    for file in &BUILT_IN {
        let path = Path::new(file.path);
        assert_eq!(disk.read(path).unwrap(), built_in.read(path).unwrap());
        let mut streamed = Vec::new();
        disk.open(path).unwrap().read_to_end(&mut streamed).unwrap();
        assert_eq!(streamed, file.bytes);
    }
    for folder in ["", "packs", "packs/base", "packs/base/lang/fr"] {
        let path = Path::new(folder);
        assert_eq!(disk.list(path).unwrap(), built_in.list(path).unwrap());
    }
    std::fs::remove_dir_all(dir).unwrap();
}

#[test]
fn mods_folder_overrides_one_file_and_adds_packs() {
    let mods = temp("mods");
    write(&mods.join("base/blocks/stone.ron"), "modded stone");
    write(&mods.join("extra/pack.ron"), "(namespace: \"extra\")");
    let root = mount(
        "test-mods",
        Vfs::new(vec![
            Layer::disk_at("packs", &mods),
            Layer::Embedded(&BUILT_IN),
        ]),
    );
    let stone = read_to_string(&root.join("packs/base/blocks/stone.ron")).unwrap();
    assert_eq!(stone, "modded stone");
    let manifest = read_to_string(&root.join("packs/base/pack.ron")).unwrap();
    assert!(matches!(manifest, Cow::Borrowed(_)));
    let packs = read_dir(&root.join("packs")).unwrap();
    assert_eq!(packs, [root.join("packs/base"), root.join("packs/extra")]);
    assert_eq!(
        read_dir(&root).unwrap(),
        [root.join("packs"), root.join("ui")]
    );
    assert!(is_dir(&root.join("packs/extra")));
    assert!(is_file(&root.join("packs/extra/pack.ron")));
    std::fs::remove_dir_all(mods).unwrap();
}

#[test]
fn plain_paths_and_unknown_mounts() {
    let dir = temp("plain");
    write(&dir.join("a.txt"), "on disk");
    assert_eq!(read_to_string(&dir.join("a.txt")).unwrap(), "on disk");
    assert_eq!(read_dir(&dir).unwrap(), [dir.join("a.txt")]);
    assert!(!is_file(Path::new("<never-mounted>/a.txt")));
    assert!(read(Path::new("<never-mounted>/a.txt")).is_err());
    std::fs::remove_dir_all(dir).unwrap();
}

#[test]
fn nothing_leaves_a_mods_folder() {
    let dir = temp("escape");
    write(&dir.join("secret.txt"), "outside");
    write(&dir.join("mods/base/.hidden"), "hidden");
    write(&dir.join("mods/base/pack.ron"), "modded");
    let vfs = Vfs::new(vec![Layer::disk_at("packs", dir.join("mods"))]);
    for path in [
        "packs/../secret.txt",
        "packs/base/../../secret.txt",
        "../secret.txt",
    ] {
        let path = Path::new(path);
        assert!(vfs.read(path).is_err(), "{}", path.display());
        assert!(vfs.open(path).is_err(), "{}", path.display());
        assert_eq!(vfs.kind(path), None, "{}", path.display());
    }
    assert!(vfs.list(Path::new("packs/..")).is_err());
    assert!(vfs.read(Path::new("packs/base/.hidden")).is_err());
    assert_eq!(vfs.list(Path::new("packs/base")).unwrap(), ["pack.ron"]);
    std::fs::remove_dir_all(dir).unwrap();
}

#[test]
fn nothing_leaves_a_mount() {
    let dir = temp("escape-mount");
    write(&dir.join("secret.txt"), "outside");
    let root = mount(
        "test-escape",
        Vfs::new(vec![
            Layer::disk_at("packs", dir.join("mods")),
            Layer::disk(dir.join("assets")),
            Layer::Embedded(&BUILT_IN),
        ]),
    );
    std::fs::create_dir_all(dir.join("mods")).unwrap();
    std::fs::create_dir_all(dir.join("assets")).unwrap();
    for rel in [
        "../secret.txt",
        "packs/../../secret.txt",
        "ui/../../secret.txt",
    ] {
        let path = root.join(rel);
        assert!(read(&path).is_err(), "{rel}");
        assert!(open(&path).is_err(), "{rel}");
        assert_eq!(kind(&path), None, "{rel}");
        assert!(read_dir(&root.join(rel).join("..")).is_err(), "{rel}");
    }
    assert!(read_dir(&root.join("..")).is_err());
    std::fs::remove_dir_all(dir).unwrap();
}
