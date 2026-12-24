//! What the skin editor offers: parts painted one over the other (`skin_parts/`) and the
//! colours of each area (`skin_colors/`). A choice among them is a `SkinDesign`, the same
//! picture on every machine that has the same packs. Only looks: resource packs may change
//! them.

use crate::id::Identifier;
use crate::pack::{PackError, PackSet, Sourced, nothing_to_remove};
use crate::rng::Rng;
use crate::texture::{
    ColorRef, HexColor, Palette, Ramp, Rgba, RgbaImage, SkinLayer, paint_layers, paint_skin,
    seed_of,
};
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, BTreeSet};

/// Pixels of a player's skin: its places are the same for good (docs/guide-textures.md).
pub const PLAYER_SKIN_SIZE: (u32, u32) = (64, 64);
/// Most colours one area offers: a row of the editor.
const MAX_COLORS: usize = 12;

/// In the order they are painted.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub enum SkinPartKind {
    Body,
    Face,
    Outfit,
    Hair,
}

impl SkinPartKind {
    pub const ALL: [Self; 4] = [Self::Body, Self::Face, Self::Outfit, Self::Hair];

    pub fn translation_key(self) -> &'static str {
        match self {
            Self::Body => "skin-kind-body",
            Self::Face => "skin-kind-face",
            Self::Outfit => "skin-kind-outfit",
            Self::Hair => "skin-kind-hair",
        }
    }
}

/// `skin_parts/<name>.ron`: layers as in `skins/`, on a picture of 64 × 64 pixels.
#[derive(Debug, Clone, Deserialize)]
#[serde(rename = "SkinPart", deny_unknown_fields)]
pub struct SkinPartDef {
    pub kind: SkinPartKind,
    /// The lowest comes first, and is worn until another is chosen.
    #[serde(default)]
    pub order: i32,
    #[serde(default)]
    pub colors: BTreeMap<char, ColorRef>,
    pub layers: Vec<SkinLayer>,
}

/// `skin_colors/<name>.ron`: a palette ramp the player may recolour.
#[derive(Debug, Clone, Deserialize)]
#[serde(rename = "SkinColor", deny_unknown_fields)]
pub struct SkinColorDef {
    pub ramp: String,
    #[serde(default)]
    pub order: i32,
    /// Offered besides the colour the ramp already has.
    pub colors: Vec<HexColor>,
}

#[derive(Debug, Clone)]
pub struct SkinPart {
    pub id: Identifier,
    def: SkinPartDef,
}

#[derive(Debug, Clone, PartialEq)]
pub struct SkinArea {
    pub id: Identifier,
    /// The first is the default one.
    pub swatches: Vec<Rgba>,
    ramp: String,
    shades: Ramp,
}

/// What a player chose, by name: small enough to travel with them. Whatever is left out,
/// or gone from the packs, is the first of its kind.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct SkinDesign {
    pub parts: BTreeMap<SkinPartKind, Identifier>,
    pub colors: BTreeMap<Identifier, HexColor>,
}

#[derive(Debug, Clone, Default)]
pub struct SkinMaker {
    parts: Vec<SkinPart>,
    areas: Vec<SkinArea>,
    palette: Palette,
}

impl SkinMaker {
    pub(super) fn load(packs: &PackSet, palette: &Palette, errors: &mut Vec<PackError>) -> Self {
        let paintable = |id: &Identifier, def: &SkinPartDef| {
            // Painted once alone: what works here works in every design.
            let look = (palette, &BTreeMap::new(), seed_of(id));
            paint_skin(PLAYER_SKIN_SIZE, &def.colors, &def.layers, look).map(drop)
        };
        let parts = packs.checked("skin_parts", BTreeMap::new(), paintable, errors);
        let missing = parts.missing.iter();
        errors.extend(missing.map(|(id, file)| nothing_to_remove("skin_parts", id, file)));
        let parts = parts.entries.into_iter();
        let mut maker = Self {
            parts: parts
                .map(|(id, part)| SkinPart {
                    id,
                    def: part.value,
                })
                .collect(),
            palette: palette.clone(),
            ..Self::default()
        };
        maker.parts.sort_by_key(|part| part.def.order);
        let mut areas = Vec::new();
        for (id, Sourced { value, source }) in packs.layered::<SkinColorDef>("skin_colors", errors)
        {
            match maker.area(id, &value) {
                Ok(area) => areas.push((value.order, area)),
                Err(message) => errors.push(PackError::invalid(&source, message)),
            }
        }
        areas.sort_by_key(|(order, _)| *order);
        maker.areas = areas.into_iter().map(|(_, area)| area).collect();
        maker
    }

    fn area(&self, id: Identifier, def: &SkinColorDef) -> Result<SkinArea, String> {
        let shades = self.palette.ramp(&def.ramp);
        let shades = shades.ok_or_else(|| format!("unknown palette ramp `{}`", def.ramp))?;
        if def.colors.len() >= MAX_COLORS {
            return Err(format!("at most {} colours", MAX_COLORS - 1));
        }
        let mut swatches = vec![shades[shades.len() / 2]];
        swatches.extend(def.colors.iter().map(|color| opaque(color.0)));
        Ok(SkinArea {
            id,
            swatches,
            ramp: def.ramp.clone(),
            shades: shades.clone(),
        })
    }

    /// The choices of a kind, in order.
    pub fn parts(&self, kind: SkinPartKind) -> impl Iterator<Item = &SkinPart> {
        self.parts.iter().filter(move |part| part.def.kind == kind)
    }

    /// The part `design` shows for a kind.
    pub fn part(&self, design: &SkinDesign, kind: SkinPartKind) -> Option<&SkinPart> {
        let named = design.parts.get(&kind);
        let chosen = named.and_then(|id| self.parts(kind).find(|part| part.id == *id));
        chosen.or_else(|| self.parts(kind).next())
    }

    /// The areas `design` shows somewhere, in order.
    pub fn areas(&self, design: &SkinDesign) -> Vec<&SkinArea> {
        let parts = (SkinPartKind::ALL.into_iter()).filter_map(|kind| self.part(design, kind));
        let ramps: BTreeSet<&str> = parts.flat_map(SkinPart::ramps).collect();
        let areas = self.areas.iter();
        areas
            .filter(|area| ramps.contains(area.ramp.as_str()))
            .collect()
    }

    pub fn all_areas(&self) -> &[SkinArea] {
        &self.areas
    }

    /// The skin `design` describes; clear where the packs define nothing.
    pub fn paint(&self, design: &SkinDesign) -> RgbaImage {
        let mut palette = self.palette.clone();
        for area in &self.areas {
            if let Some(color) = design.colors.get(&area.id) {
                palette.set(&area.ramp, area.shades_of(opaque(color.0)));
            }
        }
        let (width, height) = PLAYER_SKIN_SIZE;
        let mut image = RgbaImage::new(width, height, Rgba([0; 4]));
        for part in (SkinPartKind::ALL.into_iter()).filter_map(|kind| self.part(design, kind)) {
            let look = (&palette, &BTreeMap::new(), seed_of(&part.id));
            // Cannot fail: `load` did the same.
            if let Err(error) = paint_layers(&mut image, &part.def.colors, &part.def.layers, look) {
                tracing::warn!(part = %part.id, %error, "part of a skin left out");
            }
        }
        image
    }

    /// Any part of each kind, any of the colours offered.
    pub fn random(&self, rng: &mut Rng) -> SkinDesign {
        let mut pick = |count: usize| (rng.next_u64() % count.max(1) as u64) as usize;
        let parts = SkinPartKind::ALL.into_iter().filter_map(|kind| {
            let choice = pick(self.parts(kind).count());
            Some((kind, self.parts(kind).nth(choice)?.id.clone()))
        });
        let parts = parts.collect();
        let colors = self.areas.iter().map(|area| {
            let swatch = area.swatches[pick(area.swatches.len())];
            (area.id.clone(), HexColor(swatch))
        });
        SkinDesign {
            parts,
            colors: colors.collect(),
        }
    }
}

impl SkinPart {
    fn ramps(&self) -> impl Iterator<Item = &str> {
        let drawn = self.def.colors.values().filter_map(|color| match color {
            ColorRef::Ramp(ramp, _) => Some(ramp.as_str()),
            ColorRef::Hex(_) => None,
        });
        drawn.chain(self.def.layers.iter().filter_map(SkinLayer::ramp))
    }
}

impl SkinArea {
    pub fn color(&self, design: &SkinDesign) -> Rgba {
        let chosen = design.colors.get(&self.id);
        chosen.map_or(self.swatches[0], |color| opaque(color.0))
    }

    /// Dark to light around `color`, as far apart as in the ramp of the packs.
    fn shades_of(&self, color: Rgba) -> Ramp {
        let middle = self.swatches[0];
        if color == middle {
            return self.shades.clone();
        }
        let light = |Rgba([r, g, b, _]): Rgba| {
            (0.3 * f32::from(r) + 0.59 * f32::from(g) + 0.11 * f32::from(b)).max(1.0)
        };
        let shade = |level: &Rgba| {
            let ratio = light(*level) / light(middle);
            let part = |c: u8| (f32::from(c) * ratio + (ratio - 1.0) * RELIEF).round() as u8;
            let Rgba([r, g, b, _]) = color;
            Rgba::rgb(part(r), part(g), part(b))
        };
        self.shades.iter().map(shade).collect()
    }
}

/// Keeps some difference between the shades of the darkest colours.
const RELIEF: f32 = 24.0;

fn opaque(Rgba([r, g, b, _]): Rgba) -> Rgba {
    Rgba::rgb(r, g, b)
}

#[cfg(test)]
#[path = "skin_maker_tests.rs"]
mod tests;
