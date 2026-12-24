//! Which equipment takes a dye, and where (`dyeing/<name>.ron`): ramps of its pictures that
//! turn grey to be coloured, and bands of cloth added to those that have none. The rest
//! keeps its colour, so that the material is still told apart.

use super::item::{Item, ItemKind};
use super::registry::{ItemId, Registry, RigId, SkinId};
use super::skins::SkinSources;
use super::textures::TextureSources;
use super::worn_look::WornLooks;
use super::{TextureLibrary, UNTINTED_ALPHA};
use crate::id::Identifier;
use crate::pack::{Claims, PackError, PackSet, Ranked, Sourced};
use crate::rig::Rig;
use crate::texture::{
    ColorRef, Palette, Rgba, RgbaImage, SkinLayer, TextureRecipe, paint_layers, upscale,
};
use serde::Deserialize;
use std::collections::BTreeMap;

#[derive(Debug, Clone, Default, Deserialize)]
#[serde(rename = "Dyeing", default, deny_unknown_fields)]
pub struct DyeingDef {
    /// Palette ramps that take the dye, in skins and icons, and the grey one drawn instead.
    pub swap: BTreeMap<String, String>,
    pub colors: BTreeMap<char, ColorRef>,
    /// Painted in grey over the skins.
    pub skin: Vec<SkinLayer>,
    pub items: Vec<DyedItems>,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename = "Dyed", deny_unknown_fields)]
pub struct DyedItems {
    pub names: Vec<Identifier>,
    /// Pixels painted in grey over the icon, as in a `Sprite`.
    #[serde(default)]
    pub icon: Vec<String>,
}

/// The pictures dyes colour, by item: what is clear keeps the icon's own colour.
pub type DyedIcons = BTreeMap<ItemId, RgbaImage>;

pub(super) struct Pictures<'a> {
    pub items: &'a Registry<ItemId, Item>,
    pub rigs: &'a Registry<RigId, Rig>,
    pub textures: &'a TextureLibrary,
    pub icons: &'a TextureSources,
    pub skins: &'a SkinSources,
    pub palette: &'a Palette,
}

/// Adds the dyed skins to `skins`, names them in `looks`, and gives the icons.
pub(super) fn load_dyeing(
    packs: &PackSet,
    pictures: &Pictures<'_>,
    (skins, looks): (&mut Registry<SkinId, RgbaImage>, &mut WornLooks),
    errors: &mut Vec<PackError>,
) -> DyedIcons {
    let mut icons = DyedIcons::new();
    let mut claims = Claims::default();
    for Ranked { rank, id, entry } in packs.ranked::<DyeingDef>("dyeing", errors) {
        let Sourced { value, source } = entry;
        for dyed in &value.items {
            for name in &dyed.names {
                claims.claim(rank, format!("`{name}`"), &source, errors);
                let done = value.dye(name, dyed, (pictures, &id), (skins, looks));
                match done {
                    Ok((item, icon)) => {
                        icons.insert(item, icon);
                    }
                    Err(message) => errors.push(PackError::invalid(&source, message)),
                }
            }
        }
    }
    icons
}

impl DyeingDef {
    fn dye(
        &self,
        name: &Identifier,
        dyed: &DyedItems,
        (pictures, id): (&Pictures<'_>, &Identifier),
        (skins, looks): (&mut Registry<SkinId, RgbaImage>, &mut WornLooks),
    ) -> Result<(ItemId, RgbaImage), String> {
        let item = pictures.items.key(name);
        let item = item.ok_or_else(|| format!("unknown item `{name}`"))?;
        let icon = self.icon(item, dyed, pictures)?;
        for layer in looks.layers_mut(item) {
            let plain = match &layer.skin {
                Some(skin) => skin.clone(),
                None => {
                    let rig = pictures.rigs.by_identifier(&layer.rig);
                    let skin = rig.and_then(|rig| skins.identifier(rig.skin));
                    skin.ok_or("a rig without a skin")?.clone()
                }
            };
            let path = format!(
                "dyed__{}__{}__{}",
                id.name(),
                plain.namespace(),
                plain.name()
            );
            let grey = Identifier::new(id.namespace(), &path).map_err(|e| e.to_string())?;
            if skins.key(&grey).is_none() {
                let rig = pictures.rigs.by_identifier(&layer.rig);
                let size = rig.map_or((1, 1), Rig::texture_size);
                let image = self.skin((&plain, size), skins, pictures)?;
                skins.insert(grey.clone(), image).ok_or("too many skins")?;
            }
            layer.dyed = Some(grey);
        }
        Ok((item, icon))
    }

    /// `plain` with what takes the dye in grey, the rest marked to keep its colour.
    fn skin(
        &self,
        (plain, size): (&Identifier, (u32, u32)),
        skins: &Registry<SkinId, RgbaImage>,
        pictures: &Pictures<'_>,
    ) -> Result<RgbaImage, String> {
        let base = skins.by_identifier(plain);
        let base = base.ok_or_else(|| format!("unknown skin `{plain}`"))?;
        let mut grey = match pictures
            .skins
            .recolored(plain, &self.swap, pictures.palette)
        {
            Some(drawn) => drawn?,
            None if self.skin.is_empty() => greyed(base),
            None => base.clone(),
        };
        let mut bands = RgbaImage::new(size.0, size.1, Rgba([0; 4]));
        // A picture may be finer than the model asks for.
        let factor = (base.width() / size.0.max(1)).max(1);
        let look = (pictures.palette, &BTreeMap::new(), 0);
        paint_layers(&mut bands, &self.colors, &self.skin, look)?;
        for y in 0..base.height() {
            for x in 0..base.width() {
                let band = bands.get((x / factor).min(size.0 - 1), (y / factor).min(size.1 - 1));
                let own = grey.get(x, y);
                if own.0[3] == 0 {
                    continue;
                }
                let Rgba([r, g, b, a]) = own;
                if band.0[3] > 0 {
                    grey.set(x, y, band);
                } else if own == base.get(x, y) && a == u8::MAX {
                    grey.set(x, y, Rgba([r, g, b, UNTINTED_ALPHA]));
                }
            }
        }
        Ok(grey)
    }

    fn icon(
        &self,
        item: ItemId,
        dyed: &DyedItems,
        pictures: &Pictures<'_>,
    ) -> Result<RgbaImage, String> {
        let texture = match pictures.items.get(item).map(|item| item.kind) {
            Some(ItemKind::Flat(texture)) => texture,
            _ => return Err("only flat items take a dye".into()),
        };
        let library = pictures.textures;
        let plain = library.images.get(texture).ok_or("an item without icon")?;
        let name = library
            .images
            .identifier(texture)
            .ok_or("an icon without name")?;
        let grey = match pictures.icons.recolored(name, &self.swap, pictures.palette) {
            Some(drawn) => upscale(&drawn?, library.resolution),
            None if dyed.icon.is_empty() => greyed(plain),
            None => plain.clone(),
        };
        let mut icon = RgbaImage::new(plain.width(), plain.height(), Rgba([0; 4]));
        for y in 0..plain.height() {
            for x in 0..plain.width() {
                if grey.get(x, y) != plain.get(x, y) {
                    icon.set(x, y, grey.get(x, y));
                }
            }
        }
        if !dyed.icon.is_empty() {
            let bands = TextureRecipe::Sprite {
                colors: self.colors.clone(),
                rows: dyed.icon.clone(),
            };
            let bands = pictures.icons.drawn(&bands, pictures.palette)?;
            let bands = upscale(&bands, library.resolution);
            for y in 0..icon.height() {
                for x in 0..icon.width() {
                    if bands.get(x, y).0[3] > 0 {
                        icon.set(x, y, bands.get(x, y));
                    }
                }
            }
        }
        Ok(icon)
    }
}

/// A picture no ramp describes, all in grey as light as those meant to be painted.
fn greyed(image: &RgbaImage) -> RgbaImage {
    let light =
        |Rgba([r, g, b, _]): Rgba| 0.3 * f32::from(r) + 0.59 * f32::from(g) + 0.11 * f32::from(b);
    let places = |image: &RgbaImage| {
        let (width, height) = (image.width(), image.height());
        (0..height).flat_map(move |y| (0..width).map(move |x| (x, y)))
    };
    let solid: Vec<_> = (places(image))
        .map(|(x, y)| image.get(x, y))
        .filter(|color| color.0[3] > 0)
        .map(light)
        .collect();
    let mean = solid.iter().sum::<f32>() / solid.len().max(1) as f32;
    let mut grey = image.clone();
    for (x, y) in places(image) {
        let color = image.get(x, y);
        let level = (light(color) * PAINTED_LIGHT / mean.max(1.0))
            .round()
            .min(255.0) as u8;
        grey.set(x, y, Rgba([level, level, level, color.0[3]]));
    }
    grey
}

const PAINTED_LIGHT: f32 = 200.0;

#[cfg(test)]
#[path = "dyeing_tests.rs"]
#[allow(clippy::unwrap_used)]
mod tests;
