//! The colours of dyes (`dyes/`), and blocks painted with them: one grey drawing for
//! sixteen colours, multiplied by the colour when it is drawn (`Tint`, like the grass).

use super::item::Item;
use super::registry::{ItemId, Registry};
use super::tint::{Tint, UNTINTED_ALPHA};
use crate::id::Identifier;
use crate::pack::{PackError, PackSet, Sourced};
use crate::texture::{HexColor, Rgba, RgbaImage};
use serde::Deserialize;
use std::collections::BTreeMap;
use std::path::Path;

/// Brightness of the textures meant to be painted that shows a dye's colour as it is.
const PAINTED_GREY: f32 = 200.0;

/// `dyes/<name>.ron`.
#[derive(Debug, Clone, Deserialize)]
#[serde(rename = "Dye", deny_unknown_fields)]
pub struct DyeDef {
    pub color: HexColor,
    /// Place in every list of colours.
    pub order: u16,
    /// The item that dyes.
    pub item: Identifier,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Dye {
    pub id: Identifier,
    pub color: Rgba,
    pub item: Identifier,
}

/// Every dye, in order.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Dyes(Vec<Dye>);

impl Dyes {
    pub fn load(packs: &PackSet, errors: &mut Vec<PackError>) -> Self {
        let mut found: Vec<(u16, Dye)> = (packs.layered::<DyeDef>("dyes", errors).into_iter())
            .map(|(id, Sourced { value, .. })| {
                let dye = Dye {
                    id,
                    color: value.color.0,
                    item: value.item,
                };
                (value.order, dye)
            })
            .collect();
        found.sort_by_key(|(order, _)| *order);
        Self(found.into_iter().map(|(_, dye)| dye).collect())
    }

    pub fn iter(&self) -> impl Iterator<Item = &Dye> {
        self.0.iter()
    }

    pub fn get(&self, id: &Identifier) -> Option<&Dye> {
        self.0.iter().find(|dye| dye.id == *id)
    }

    /// The dye each item is.
    pub(super) fn by_item(
        &self,
        items: &Registry<ItemId, Item>,
        errors: &mut Vec<PackError>,
    ) -> BTreeMap<ItemId, Identifier> {
        let mut found = BTreeMap::new();
        for dye in &self.0 {
            match items.key(&dye.item) {
                Some(item) => {
                    found.insert(item, dye.id.clone());
                }
                None => errors.push(PackError::invalid(
                    Path::new("dyes"),
                    format!("dye `{}`: unknown item `{}`", dye.id, dye.item),
                )),
            }
        }
        found
    }
}

impl super::Content {
    /// Where an item goes in a list: with its material, or among the dyes, in order.
    pub fn place_in_lists<'a>(
        &'a self,
        item: ItemId,
        name: &'a Identifier,
    ) -> (&'a Identifier, usize) {
        let dye = self.dye_items.get(&item);
        let order = dye.and_then(|dye| self.dyes.iter().position(|other| other.id == *dye));
        match (order, self.dyes.iter().next()) {
            (Some(order), Some(first)) => (&first.item, order),
            _ => self.families.place(name),
        }
    }
}

/// `paint` of a block or an item: the dye its grey texture takes.
#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(rename = "Paint", deny_unknown_fields)]
pub struct PaintDef {
    pub dye: Identifier,
    /// The matter showing through the dye (terracotta stays earthy).
    #[serde(default)]
    pub over: Option<HexColor>,
    /// How much of the dye is seen over it, 0 to 1.
    #[serde(default = "whole")]
    pub strength: f32,
    /// The pixels of the texture with alpha 254 keep their colour (the pole of a banner).
    #[serde(default)]
    pub masked: bool,
}

/// The colour multiplying the textures of a painted block or item.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Paint {
    pub tint: Tint,
    pub masked: bool,
}

fn whole() -> f32 {
    1.0
}

impl PaintDef {
    pub(super) fn resolve(
        &self,
        dyes: &Dyes,
        source: &Path,
        errors: &mut Vec<PackError>,
    ) -> Option<Paint> {
        let Some(dye) = dyes.get(&self.dye) else {
            errors.push(PackError::invalid(
                source,
                format!("paint: unknown dye `{}`", self.dye),
            ));
            return None;
        };
        let over = self.over.map_or(dye.color, |over| over.0);
        let strength = self.strength.clamp(0.0, 1.0);
        let color = std::array::from_fn(|i| {
            f32::from(over.0[i]) + (f32::from(dye.color.0[i]) - f32::from(over.0[i])) * strength
        });
        Some(Paint {
            tint: Tint::from_factors(color.map(|c| c / PAINTED_GREY)),
            masked: self.masked,
        })
    }
}

impl Paint {
    /// The colour of a dye alone (a layer of a banner).
    pub fn of(color: Rgba) -> Self {
        let [r, g, b, _] = color.0;
        Self {
            tint: Tint::from_factors([r, g, b].map(|c| f32::from(c) / PAINTED_GREY)),
            masked: false,
        }
    }

    pub fn pixel(self, color: Rgba) -> Rgba {
        let Rgba([r, g, b, a]) = color;
        if self.masked && a == UNTINTED_ALPHA {
            return color;
        }
        let [x, y, z] = self.tint.factors();
        let channel = |c: u8, factor: f32| (f32::from(c) * factor).round().min(255.0) as u8;
        Rgba([channel(r, x), channel(g, y), channel(b, z), a])
    }

    /// `image` as it looks once painted (icons, the wiki).
    pub fn image(self, image: &RgbaImage) -> RgbaImage {
        let mut painted = image.clone();
        for y in 0..image.height() {
            for x in 0..image.width() {
                painted.set(x, y, self.pixel(image.get(x, y)));
            }
        }
        painted
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_grey_pixel_takes_the_colour_of_the_dye() {
        let paint = Paint::of(Rgba([100, 200, 40, 255]));
        let Rgba([r, g, b, a]) = paint.pixel(Rgba([200, 200, 200, 255]));
        assert!(r.abs_diff(100) <= 1 && g.abs_diff(200) <= 1 && b.abs_diff(40) <= 1);
        assert_eq!(a, 255);
        let kept = Rgba([10, 20, 30, UNTINTED_ALPHA]);
        assert_ne!(paint.pixel(kept), kept);
        let masked = Paint {
            masked: true,
            ..paint
        };
        assert_eq!(masked.pixel(kept), kept);
    }
}
