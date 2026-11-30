use super::reader::AssetReader;
use std::borrow::Cow;
use std::collections::BTreeSet;
use std::io;
use std::path::{Component, Path, PathBuf};

/// A file built into the executable, `path` relative to the assets root with `/`.
#[derive(Debug, Clone, Copy)]
pub struct EmbeddedFile {
    pub path: &'static str,
    pub bytes: &'static [u8],
}

/// One source of files. Embedded tables must be sorted by path (the build script does it).
#[derive(Debug, Clone)]
pub enum Layer {
    /// The folder `dir` seen at `mount` inside the virtual tree (empty: at its root).
    Disk {
        mount: PathBuf,
        dir: PathBuf,
    },
    Embedded(&'static [EmbeddedFile]),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Kind {
    File,
    Dir,
}

impl Layer {
    pub fn disk(dir: impl Into<PathBuf>) -> Self {
        Self::disk_at("", dir)
    }

    pub fn disk_at(mount: impl Into<PathBuf>, dir: impl Into<PathBuf>) -> Self {
        Self::Disk {
            mount: mount.into(),
            dir: dir.into(),
        }
    }

    pub(super) fn read(&self, rel: &Path) -> io::Result<Cow<'static, [u8]>> {
        match self {
            Self::Disk { .. } => std::fs::read(self.on_disk(rel)?).map(Cow::Owned),
            Self::Embedded(files) => find(files, rel).map(|file| Cow::Borrowed(file.bytes)),
        }
    }

    pub(super) fn open(&self, rel: &Path) -> io::Result<AssetReader> {
        match self {
            Self::Disk { .. } => AssetReader::file(&self.on_disk(rel)?),
            Self::Embedded(files) => find(files, rel).map(|file| AssetReader::memory(file.bytes)),
        }
    }

    pub(super) fn kind(&self, rel: &Path) -> Option<Kind> {
        match self {
            Self::Disk { mount, .. } => {
                if mount_child(mount, rel).is_some() {
                    return Some(Kind::Dir);
                }
                let path = self.on_disk(rel).ok()?;
                let meta = std::fs::metadata(path).ok()?;
                Some(if meta.is_dir() { Kind::Dir } else { Kind::File })
            }
            Self::Embedded(files) => embedded_kind(files, &key(rel)?),
        }
    }

    /// Adds the names directly inside `rel`; `false` if this layer has no such folder.
    pub(super) fn list(&self, rel: &Path, names: &mut BTreeSet<String>) -> bool {
        match self {
            Self::Disk { mount, .. } => {
                if let Some(child) = mount_child(mount, rel) {
                    names.insert(child);
                    return true;
                }
                let Ok(entries) = self.on_disk(rel).and_then(std::fs::read_dir) else {
                    return false;
                };
                let found = entries
                    .flatten()
                    .filter_map(|e| e.file_name().into_string().ok())
                    .filter(|name| !is_hidden(name));
                names.extend(found);
                true
            }
            Self::Embedded(files) => key(rel).is_some_and(|key| embedded_list(files, &key, names)),
        }
    }

    fn on_disk(&self, rel: &Path) -> io::Result<PathBuf> {
        let Self::Disk { mount, dir } = self else {
            return Err(not_found());
        };
        let rest = rel.strip_prefix(mount).map_err(|_| not_found())?;
        key(rest).ok_or_else(not_found)?;
        Ok(dir.join(rest))
    }
}

pub(super) fn not_found() -> io::Error {
    io::Error::from(io::ErrorKind::NotFound)
}

/// `rel` with `/` separators; `None` for paths leaving the tree (`..`, roots, non-UTF-8)
/// and for hidden entries (`.git`…).
fn key(rel: &Path) -> Option<String> {
    let mut parts = Vec::new();
    for component in rel.components() {
        match component {
            Component::Normal(part) => parts.push(part.to_str().filter(|p| !is_hidden(p))?),
            Component::CurDir => {}
            _ => return None,
        }
    }
    Some(parts.join("/"))
}

fn is_hidden(name: &str) -> bool {
    name.starts_with('.')
}

/// The first folder of `mount` below `rel`, when `rel` is a strict parent of the mount.
fn mount_child(mount: &Path, rel: &Path) -> Option<String> {
    let rest = mount.strip_prefix(rel).ok()?;
    let first = rest.components().next()?;
    first.as_os_str().to_str().map(str::to_owned)
}

fn find(files: &'static [EmbeddedFile], rel: &Path) -> io::Result<&'static EmbeddedFile> {
    let key = key(rel).ok_or_else(not_found)?;
    let index = files
        .binary_search_by(|file| file.path.cmp(&key))
        .map_err(|_| not_found())?;
    Ok(&files[index])
}

fn below<'a>(files: &'a [EmbeddedFile], key: &str) -> impl Iterator<Item = &'a str> {
    let prefix = if key.is_empty() {
        String::new()
    } else {
        format!("{key}/")
    };
    let start = files.partition_point(|file| file.path < prefix.as_str());
    files[start..]
        .iter()
        .map_while(move |file| file.path.strip_prefix(prefix.as_str()))
}

fn embedded_kind(files: &[EmbeddedFile], key: &str) -> Option<Kind> {
    if files.binary_search_by(|file| file.path.cmp(key)).is_ok() {
        return Some(Kind::File);
    }
    below(files, key).next().map(|_| Kind::Dir)
}

fn embedded_list(files: &[EmbeddedFile], key: &str, names: &mut BTreeSet<String>) -> bool {
    let mut any = false;
    for rest in below(files, key) {
        let name = rest.split('/').next().unwrap_or(rest);
        names.insert(name.to_owned());
        any = true;
    }
    any
}
