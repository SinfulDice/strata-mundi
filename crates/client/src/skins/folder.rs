//! The pictures players put in their skins folder, read with suspicion: whatever is wrong
//! with one is told in words that say what to correct.

use std::fs::File;
use std::io::Read;
use std::path::{Component, Path, PathBuf};
use strata_core::content::{decode_png, png_size};
use strata_core::files::write_atomic;
use strata_core::rig::Rig;
use strata_core::texture::{MAX_SKIN_SIDE, RgbaImage};

/// Far more than the largest skin takes, uncompressed.
const MAX_BYTES: u64 = 4 << 20;
/// Files listed at most.
const MAX_FILES: usize = 500;
const SIGNATURE: &[u8] = b"\x89PNG\r\n\x1a\n";
/// Not listed: these pictures are not skins.
const GUIDE: &str = "guide/guide.png";

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SkinError {
    /// Gone, or the system refuses to read it.
    Unreadable,
    TooHeavy,
    NotPng,
    /// Cut short or damaged.
    Broken,
    Size((u32, u32)),
    /// The first clear pixel where the skin must be painted.
    Hole((u32, u32)),
}

#[derive(Debug, Clone)]
pub struct SkinFolder {
    dir: PathBuf,
}

impl SkinFolder {
    pub fn new(dir: PathBuf) -> Self {
        Self { dir }
    }

    pub fn path(&self) -> &Path {
        &self.dir
    }

    /// Makes the folder if needed; the names of its pictures, in order.
    pub fn list(&self) -> Vec<String> {
        if let Err(error) = std::fs::create_dir_all(&self.dir) {
            tracing::warn!(%error, dir = %self.dir.display(), "no skins folder");
        }
        let Ok(entries) = std::fs::read_dir(&self.dir) else {
            return Vec::new();
        };
        let mut names: Vec<String> = (entries.flatten())
            .filter(|entry| entry.path().is_file())
            .filter_map(|entry| entry.file_name().into_string().ok())
            .filter(|name| is_png(name))
            .collect();
        names.sort_by_key(|name| name.to_lowercase());
        if names.len() > MAX_FILES {
            let left_out = names.len() - MAX_FILES;
            tracing::warn!(
                left_out,
                "too many skins in the folder: the first ones are listed"
            );
            names.truncate(MAX_FILES);
        }
        names
    }

    /// The skin in file `name`, if the model `rig` can wear it.
    pub fn read(&self, name: &str, rig: &Rig) -> Result<RgbaImage, SkinError> {
        let bytes = self.bytes(name)?;
        if !bytes.starts_with(SIGNATURE) {
            return Err(SkinError::NotPng);
        }
        // The size it claims is judged before any memory is taken for its pixels.
        let size = png_size(&bytes).map_err(|_| SkinError::Broken)?;
        let (width, height) = rig.texture_size();
        let factor = size.0 / width.max(1);
        let fits = factor > 0
            && (
                u64::from(width * factor),
                u64::from(height) * u64::from(factor),
            ) == (size.0.into(), size.1.into());
        if !fits || size.0.max(size.1) > MAX_SKIN_SIDE {
            return Err(SkinError::Size(size));
        }
        let image = decode_png(&bytes).map_err(|_| SkinError::Broken)?;
        match rig.hole_in(&image) {
            Some(at) => Err(SkinError::Hole(at)),
            None => Ok(image),
        }
    }

    fn bytes(&self, name: &str) -> Result<Vec<u8>, SkinError> {
        let path = self.file(name).ok_or(SkinError::Unreadable)?;
        // A pipe or a device would never end.
        if !path.is_file() {
            return Err(SkinError::Unreadable);
        }
        let mut bytes = Vec::new();
        let read = File::open(path).and_then(|f| f.take(MAX_BYTES + 1).read_to_end(&mut bytes));
        match read {
            Ok(_) if bytes.len() as u64 > MAX_BYTES => Err(SkinError::TooHeavy),
            Ok(_) => Ok(bytes),
            Err(_) => Err(SkinError::Unreadable),
        }
    }

    /// `None` for a name that leads out of the folder.
    fn file(&self, name: &str) -> Option<PathBuf> {
        let mut parts = Path::new(name).components();
        match (parts.next(), parts.next()) {
            (Some(Component::Normal(part)), None) if part == name => Some(self.dir.join(name)),
            _ => None,
        }
    }

    /// Writes `image` as `<stem>.png`, or `<stem>-2.png`… so that no file is lost; its name.
    pub fn add(&self, stem: &str, image: &RgbaImage) -> Option<String> {
        let names = (1..=999).map(|n| match n {
            1 => format!("{stem}.png"),
            _ => format!("{stem}-{n}.png"),
        });
        let name = names
            .into_iter()
            .find(|name| !self.dir.join(name).exists())?;
        self.write(&name, image).then_some(name)
    }

    /// The guide, in its own folder; the one before is replaced.
    pub fn write_guide(&self, image: &RgbaImage) -> Option<&'static str> {
        self.write(GUIDE, image).then_some(GUIDE)
    }

    fn write(&self, name: &str, image: &RgbaImage) -> bool {
        let Some(png) = crate::screenshot::encode_png(image) else {
            return false;
        };
        let written = write_atomic(&self.dir.join(name), &png);
        if let Err(error) = &written {
            tracing::warn!(%error, name, "picture not written");
        }
        written.is_ok()
    }
}

fn is_png(name: &str) -> bool {
    let extension = Path::new(name).extension();
    extension.is_some_and(|e| e.eq_ignore_ascii_case("png"))
}
