//! Asset files seen through mounts, so the game runs from a single executable.
//!
//! A mount is a stack of layers (mods folder, `assets/` on the disk, files built into the
//! executable), searched from the first: a file of an upper layer hides the same file below,
//! folders are merged. Its files have virtual paths below `<name>` (`mount`); any other
//! path is read from the disk as is, so tests and tools keep using plain folders.

mod layer;
mod reader;
#[cfg(test)]
mod tests;

pub use layer::{EmbeddedFile, Kind, Layer};
pub use reader::AssetReader;

use layer::not_found;
use std::borrow::Cow;
use std::collections::BTreeSet;
use std::io;
use std::path::{Component, Path, PathBuf};
use std::sync::{Arc, PoisonError, RwLock};

/// Layers by priority, the first winning.
#[derive(Debug, Clone, Default)]
pub struct Vfs {
    layers: Vec<Layer>,
}

impl Vfs {
    pub fn new(layers: Vec<Layer>) -> Self {
        Self { layers }
    }

    pub fn layers(&self) -> &[Layer] {
        &self.layers
    }

    pub fn read(&self, rel: &Path) -> io::Result<Cow<'static, [u8]>> {
        self.first(|layer| layer.read(rel))
    }

    pub fn open(&self, rel: &Path) -> io::Result<AssetReader> {
        self.first(|layer| layer.open(rel))
    }

    pub fn kind(&self, rel: &Path) -> Option<Kind> {
        self.layers.iter().find_map(|layer| layer.kind(rel))
    }

    /// Names inside the folder `rel`, every layer merged, sorted.
    pub fn list(&self, rel: &Path) -> io::Result<Vec<String>> {
        let mut names = BTreeSet::new();
        let mut found = false;
        for layer in &self.layers {
            found |= layer.list(rel, &mut names);
        }
        found
            .then(|| names.into_iter().collect())
            .ok_or_else(not_found)
    }

    /// The first layer holding the file; a real read error stops the search.
    fn first<T>(&self, mut get: impl FnMut(&Layer) -> io::Result<T>) -> io::Result<T> {
        for layer in &self.layers {
            match get(layer) {
                Err(error) if error.kind() == io::ErrorKind::NotFound => {}
                result => return result,
            }
        }
        Err(not_found())
    }
}

static MOUNTS: RwLock<Vec<(String, Arc<Vfs>)>> = RwLock::new(Vec::new());

/// Makes `vfs` reachable below the returned root `<name>`, replacing an earlier mount.
pub fn mount(name: &str, vfs: Vfs) -> PathBuf {
    let mut mounts = MOUNTS.write().unwrap_or_else(PoisonError::into_inner);
    mounts.retain(|(mounted, _)| mounted != name);
    mounts.push((name.to_owned(), Arc::new(vfs)));
    PathBuf::from(format!("<{name}>"))
}

enum Target {
    Disk,
    Mounted(Arc<Vfs>, PathBuf),
}

fn target(path: &Path) -> io::Result<Target> {
    let mut components = path.components();
    let Some(Component::Normal(first)) = components.next() else {
        return Ok(Target::Disk);
    };
    let Some(name) = first
        .to_str()
        .and_then(|first| first.strip_prefix('<')?.strip_suffix('>'))
    else {
        return Ok(Target::Disk);
    };
    let mounts = MOUNTS.read().unwrap_or_else(PoisonError::into_inner);
    let (_, vfs) = mounts
        .iter()
        .find(|(mounted, _)| mounted == name)
        .ok_or_else(not_found)?;
    Ok(Target::Mounted(
        Arc::clone(vfs),
        components.as_path().to_owned(),
    ))
}

/// Built-in files are borrowed, never copied.
pub fn read(path: &Path) -> io::Result<Cow<'static, [u8]>> {
    match target(path)? {
        Target::Disk => std::fs::read(path).map(Cow::Owned),
        Target::Mounted(vfs, rel) => vfs.read(&rel),
    }
}

pub fn read_to_string(path: &Path) -> io::Result<Cow<'static, str>> {
    let invalid = |_| io::Error::new(io::ErrorKind::InvalidData, "file is not UTF-8");
    match read(path)? {
        Cow::Borrowed(bytes) => std::str::from_utf8(bytes)
            .map(Cow::Borrowed)
            .map_err(invalid),
        Cow::Owned(bytes) => String::from_utf8(bytes)
            .map(Cow::Owned)
            .map_err(|e| invalid(e.utf8_error())),
    }
}

pub fn open(path: &Path) -> io::Result<AssetReader> {
    match target(path)? {
        Target::Disk => AssetReader::file(path),
        Target::Mounted(vfs, rel) => vfs.open(&rel),
    }
}

pub fn kind(path: &Path) -> Option<Kind> {
    match target(path).ok()? {
        Target::Disk => {
            let meta = std::fs::metadata(path).ok()?;
            Some(if meta.is_dir() { Kind::Dir } else { Kind::File })
        }
        Target::Mounted(vfs, rel) => vfs.kind(&rel),
    }
}

pub fn is_file(path: &Path) -> bool {
    kind(path) == Some(Kind::File)
}

pub fn is_dir(path: &Path) -> bool {
    kind(path) == Some(Kind::Dir)
}

/// Full paths of the entries of the folder `path`, sorted.
pub fn read_dir(path: &Path) -> io::Result<Vec<PathBuf>> {
    let mut entries: Vec<PathBuf> = match target(path)? {
        Target::Disk => std::fs::read_dir(path)?
            .flatten()
            .map(|entry| entry.path())
            .collect(),
        Target::Mounted(vfs, rel) => vfs
            .list(&rel)?
            .into_iter()
            .map(|name| path.join(name))
            .collect(),
    };
    entries.sort();
    Ok(entries)
}
