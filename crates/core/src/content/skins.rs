//! Textures of articulated models: `skins/` of every pack, PNG over RON within a pack.

use super::png_file::{missing_texture, read_png};
use super::registry::{Registry, SkinId};
use super::textures::missing_id;
use crate::id::Identifier;
use crate::pack::{PackError, PackSet, category_files, nothing_to_remove, read_ron};
use crate::texture::{Palette, RgbaImage, SkinRecipe, check_size, compose, paint_skin, seed_of};
use std::collections::BTreeMap;
use std::path::PathBuf;

const MISSING_SIZE: u32 = 16;

enum Loaded {
    Recipe(SkinRecipe),
    Image(RgbaImage),
}

type Sources = BTreeMap<Identifier, (Loaded, PathBuf)>;

/// The skins as written, to draw them again in other colours.
pub(super) struct SkinSources(Sources);

impl SkinSources {
    /// Skin `id` with the ramps it shows swapped; `None` for a PNG.
    pub fn recolored(
        &self,
        id: &Identifier,
        swap: &BTreeMap<String, String>,
        palette: &Palette,
    ) -> Option<Result<RgbaImage, String>> {
        let Loaded::Recipe(recipe) = &self.0.get(id)?.0 else {
            return None;
        };
        Some(draw(id, recipe, swap, &self.0, palette))
    }
}

pub(super) fn load_skins(
    packs: &PackSet,
    palette: &Palette,
    errors: &mut Vec<PackError>,
) -> (Registry<SkinId, RgbaImage>, SkinSources) {
    let sources = read_sources(packs, errors);
    let mut skins = Registry::default();
    skins.insert(missing_id(), missing_texture(MISSING_SIZE));
    for (id, (loaded, path)) in &sources {
        let drawn = match loaded {
            Loaded::Image(image) => Ok(image.clone()),
            Loaded::Recipe(recipe) => draw(id, recipe, &BTreeMap::new(), &sources, palette),
        };
        let image = drawn.unwrap_or_else(|message| {
            errors.push(PackError::invalid(path, message));
            missing_texture(MISSING_SIZE)
        });
        if skins.insert(id.clone(), image).is_none() {
            errors.push(PackError::invalid(path, "too many skins"));
        }
    }
    (skins, SkinSources(sources))
}

fn draw(
    id: &Identifier,
    recipe: &SkinRecipe,
    outer: &BTreeMap<String, String>,
    sources: &Sources,
    palette: &Palette,
) -> Result<RgbaImage, String> {
    let mut swap = outer.clone();
    let (id, recipe) = match recipe {
        SkinRecipe::Recolor { base, swap: inner } => match sources.get(base) {
            Some((Loaded::Recipe(recipe), _)) => {
                swap = compose(inner, outer);
                (base, recipe)
            }
            Some((Loaded::Image(_), _)) => {
                return Err(format!("cannot recolor `{base}`: it is a PNG"));
            }
            None => return Err(format!("unknown skin `{base}`")),
        },
        drawn => (id, drawn),
    };
    match recipe {
        SkinRecipe::Skin {
            size,
            colors,
            layers,
        } => paint_skin(*size, colors, layers, (palette, &swap, seed_of(id))),
        SkinRecipe::Recolor { .. } => Err(format!("cannot recolor `{id}`: it is a recolor")),
    }
}

fn read_sources(packs: &PackSet, errors: &mut Vec<PackError>) -> Sources {
    let mut sources = Sources::new();
    for pack in packs.packs() {
        for (id, path) in category_files(pack, "skins", "ron", errors) {
            match read_ron::<SkinRecipe>(&path) {
                Ok(recipe) => {
                    sources.insert(id, (Loaded::Recipe(recipe), path));
                }
                Err(error) => errors.push(error),
            }
        }
        for (id, path) in category_files(pack, "skins", "png", errors) {
            match read_png(&path, check_size) {
                Ok(image) => {
                    sources.insert(id, (Loaded::Image(image), path));
                }
                Err(message) => errors.push(PackError::invalid(&path, message)),
            }
        }
        for id in pack.removals.get("skins") {
            if sources.remove(id).is_none() {
                let file = pack.root.join("remove.ron");
                errors.push(nothing_to_remove("skins", id, &file));
            }
        }
    }
    sources
}
