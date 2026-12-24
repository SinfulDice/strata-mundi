//! The player's own look: that of the packs, one made in the editor, or a picture of the
//! skins folder.

mod color;
mod folder;

pub use color::{from_hsv, to_hsv};
pub use folder::{SkinError, SkinFolder};

use crate::avatar::body_rig;
use crate::settings::{SkinChoice, SkinSettings};
use std::path::{Path, PathBuf};
use std::sync::Arc;
use strata_core::content::{Content, SkinDesign};
use strata_core::font::Font;
use strata_core::texture::RgbaImage;

/// What the last thing done with skins gave.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SkinNote {
    Refused(String, SkinError),
    Exported(String),
    /// The template and the guide.
    Template(String, String),
    NotWritten,
    /// The packs no longer have what the editor needs.
    Incomplete,
    /// The system has nothing to show a folder with.
    NotOpened,
}

pub struct Wardrobe {
    folder: SkinFolder,
    /// Pictures of the folder, as of the last `refresh`.
    pub files: Vec<String>,
    pub note: Option<SkinNote>,
    worn: Option<Arc<RgbaImage>>,
    made: Option<(SkinDesign, Option<Arc<RgbaImage>>)>,
}

impl Wardrobe {
    pub fn new(dir: PathBuf) -> Self {
        Self {
            folder: SkinFolder::new(dir),
            files: Vec::new(),
            note: None,
            worn: None,
            made: None,
        }
    }

    pub fn folder(&self) -> &Path {
        self.folder.path()
    }

    pub fn refresh(&mut self) {
        self.files = self.folder.list();
    }

    /// The look `chosen`, read or painted again; that of the packs if it cannot be worn.
    pub fn put_on(&mut self, chosen: &SkinSettings, content: &Content) {
        (self.made, self.note, self.worn) = (None, None, None);
        match chosen.worn {
            SkinChoice::Default => {}
            SkinChoice::Made => self.worn = self.made(&chosen.design, content),
            SkinChoice::File => self.worn = self.try_on(&chosen.file, content).map(Arc::new),
        }
        let fits = |skin: &Arc<RgbaImage>| {
            body_rig(content).is_some_and(|rig| rig.skin_factor(skin).is_some())
        };
        self.worn = self.worn.take().filter(fits);
    }

    /// `None`: the skin of the packs.
    pub fn worn(&self) -> Option<&Arc<RgbaImage>> {
        self.worn.as_ref()
    }

    /// The picture in file `name`, or a note that tells what is wrong with it.
    pub fn try_on(&mut self, name: &str, content: &Content) -> Option<RgbaImage> {
        match self.folder.read(name, body_rig(content)?) {
            Ok(image) => Some(image),
            Err(error) => {
                tracing::warn!(name, ?error, "skin not worn");
                self.note = Some(SkinNote::Refused(name.to_owned(), error));
                None
            }
        }
    }

    /// What the editor makes of `design`, kept until another is asked for; a note and none
    /// if a pack took away a part the model cannot do without.
    pub fn made(&mut self, design: &SkinDesign, content: &Content) -> Option<Arc<RgbaImage>> {
        if let Some((_, image)) = self.made.as_ref().filter(|(known, _)| known == design) {
            return image.clone();
        }
        let image = content.skin_maker.paint(design);
        let whole = body_rig(content)?.hole_in(&image).is_none();
        if !whole {
            tracing::warn!("the skin made in the editor has holes: a pack lacks a part");
            self.note = Some(SkinNote::Incomplete);
        }
        let image = whole.then(|| Arc::new(image));
        self.made = Some((design.clone(), image.clone()));
        image
    }

    /// Saves `design` as a picture to paint over.
    pub fn export(&mut self, design: &SkinDesign, content: &Content) {
        let Some(image) = self.made(design, content) else {
            self.note = Some(SkinNote::Incomplete);
            return;
        };
        let name = self.folder.add("skin", &image);
        self.note = Some(name.map_or(SkinNote::NotWritten, SkinNote::Exported));
        self.refresh();
    }

    /// Saves a skin that shows its places by colours, and a large one with their names,
    /// translated by `name`.
    pub fn export_template(
        &mut self,
        content: &Content,
        font: &Font,
        name: &dyn Fn(&str) -> String,
    ) {
        let Some(rig) = body_rig(content) else {
            return;
        };
        let template = self.folder.add("template", &rig.skin_template());
        let guide = self.folder.write_guide(&rig.skin_guide(font, name));
        let written = template.zip(guide.map(str::to_owned));
        self.note = Some(match written {
            Some((template, guide)) => SkinNote::Template(template, guide),
            None => SkinNote::NotWritten,
        });
        self.refresh();
    }
}

impl SkinNote {
    pub fn is_bad(&self) -> bool {
        !matches!(self, Self::Exported(_) | Self::Template(..))
    }

    /// Fluent message and its arguments.
    pub fn message(&self) -> (&'static str, Vec<(&'static str, String)>) {
        let at = |(x, y): &(u32, u32)| vec![("x", x.to_string()), ("y", y.to_string())];
        match self {
            Self::Refused(name, error) => {
                let (key, mut args) = match error {
                    SkinError::Unreadable => ("ui-skin-error-unreadable", Vec::new()),
                    SkinError::TooHeavy => ("ui-skin-error-heavy", Vec::new()),
                    SkinError::NotPng => ("ui-skin-error-not-png", Vec::new()),
                    SkinError::Broken => ("ui-skin-error-broken", Vec::new()),
                    SkinError::Size(size) => ("ui-skin-error-size", at(size)),
                    SkinError::Hole(place) => ("ui-skin-error-hole", at(place)),
                };
                args.push(("name", name.clone()));
                (key, args)
            }
            Self::Exported(name) => ("ui-skin-exported", vec![("name", name.clone())]),
            Self::Template(name, guide) => (
                "ui-skin-template-written",
                vec![("name", name.clone()), ("guide", guide.clone())],
            ),
            Self::NotWritten => ("ui-skin-not-written", Vec::new()),
            Self::Incomplete => ("ui-skin-incomplete", Vec::new()),
            Self::NotOpened => ("ui-skin-not-opened", Vec::new()),
        }
    }
}

#[cfg(test)]
#[allow(clippy::unwrap_used)]
mod tests;
