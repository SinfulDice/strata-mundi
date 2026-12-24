//! Banners: patterns laid one over the other on a coloured cloth, each with a dye. The
//! list is kept in the stack's data, and in the block's once hung.

use crate::content::{
    BlockId, Content, Dyes, FormKind, ItemId, ItemKind, MAX_LISTED, TextureId, TextureLibrary,
};
use crate::id::Identifier;
use crate::inventory::{DataValue, ItemData, ItemStack};
use crate::pack::{PackError, PackSet, Sourced};
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, BTreeSet};
use std::sync::LazyLock;

pub const MAX_BANNER_LAYERS: usize = 6;

/// Under which the layers are kept.
static KEY: LazyLock<Option<Identifier>> =
    LazyLock::new(|| Identifier::new("strata", "banner_layers").ok());

/// `banner_patterns/<name>.ron`.
#[derive(Debug, Clone, Deserialize)]
#[serde(rename = "BannerPattern", deny_unknown_fields)]
pub struct BannerPatternDef {
    /// Drawn in grey over the front of the banner's block, clear where the cloth shows.
    pub texture: Identifier,
    /// Place in the list of the loom.
    pub order: u16,
}

#[derive(Debug, Clone, PartialEq)]
pub struct BannerPattern {
    pub id: Identifier,
    pub texture: TextureId,
}

/// One pattern and its dye.
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct BannerLayer {
    pub pattern: Identifier,
    pub dye: Identifier,
}

/// The layers of a banner, the lowest first.
#[derive(Debug, Clone, Default, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct BannerLayers(pub Vec<BannerLayer>);

impl BannerLayers {
    /// The layers kept in some data; what is not a layer is left out.
    pub fn read_from(data: &ItemData) -> Self {
        let Some(DataValue::List(list)) = KEY.as_ref().and_then(|key| data.get(key)) else {
            return Self::default();
        };
        let layer = |value: &DataValue| match value {
            DataValue::List(pair) => match pair.as_slice() {
                [DataValue::Id(pattern), DataValue::Id(dye)] => Some(BannerLayer {
                    pattern: pattern.clone(),
                    dye: dye.clone(),
                }),
                _ => None,
            },
            _ => None,
        };
        let layers = list.iter().filter_map(layer);
        Self(layers.take(MAX_BANNER_LAYERS).collect())
    }

    pub fn write_to(&self, data: &mut ItemData) {
        let Some(key) = KEY.as_ref() else {
            return;
        };
        if self.0.is_empty() {
            data.0.remove(key);
            return;
        }
        let pair = |layer: &BannerLayer| {
            DataValue::List(vec![
                DataValue::Id(layer.pattern.clone()),
                DataValue::Id(layer.dye.clone()),
            ])
        };
        data.set(
            key.clone(),
            DataValue::List(self.0.iter().map(pair).collect()),
        );
    }

    pub fn is_empty(&self) -> bool {
        self.0.is_empty()
    }
}

/// The patterns and dyes of the active packs, and the items they go on: what the banner
/// loom knows.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Banners {
    patterns: Vec<BannerPattern>,
    /// By item: the dye it is.
    dyes: BTreeMap<ItemId, Identifier>,
    /// By item: the first block of the banner.
    items: BTreeMap<ItemId, BlockId>,
    /// Equipment that takes a dye.
    gear: BTreeSet<ItemId>,
}

impl Banners {
    pub fn load(packs: &PackSet, textures: &TextureLibrary, errors: &mut Vec<PackError>) -> Self {
        let mut found = Vec::new();
        for (id, Sourced { value, source }) in
            packs.layered::<BannerPatternDef>("banner_patterns", errors)
        {
            match textures.layer(&value.texture) {
                Some(texture) => found.push((value.order, BannerPattern { id, texture }, source)),
                None => errors.push(PackError::invalid(
                    &source,
                    format!("unknown texture `{}`", value.texture),
                )),
            }
        }
        found.sort_by_key(|(order, ..)| *order);
        for (_, pattern, source) in found.drain(found.len().min(MAX_LISTED)..) {
            let message = format!(
                "more than {MAX_LISTED} patterns: `{}` is left out",
                pattern.id
            );
            errors.push(PackError::invalid(&source, message));
        }
        Self {
            patterns: found.into_iter().map(|(_, pattern, _)| pattern).collect(),
            ..Self::default()
        }
    }

    /// Once the items are known.
    pub(crate) fn with_items(mut self, content: &Content) -> Self {
        self.dyes = content.dye_items.clone();
        self.gear = content.dyed_icons.keys().copied().collect();
        self.items = (content.items.iter())
            .filter_map(|(item, _, entry)| {
                let ItemKind::Block(block) = entry.kind else {
                    return None;
                };
                let form = content.blocks.get(block)?.form?;
                (form.kind == FormKind::Banner).then_some((item, block))
            })
            .collect();
        self
    }

    pub fn patterns(&self) -> &[BannerPattern] {
        &self.patterns
    }

    pub fn is_banner(&self, item: ItemId) -> bool {
        self.items.contains_key(&item)
    }

    /// Whether it is a piece of equipment that takes a dye.
    pub fn is_gear(&self, item: ItemId) -> bool {
        self.gear.contains(&item)
    }

    pub fn knows_dye(&self, dye: &Identifier) -> bool {
        self.dyes.values().any(|known| known == dye)
    }

    pub fn dye_of(&self, item: ItemId) -> Option<&Identifier> {
        self.dyes.get(&item)
    }

    pub fn position(&self, pattern: &Identifier) -> Option<usize> {
        self.patterns.iter().position(|other| other.id == *pattern)
    }

    /// `layers` without the patterns and dyes no active pack has, nor those past the last.
    pub fn known(&self, layers: BannerLayers) -> BannerLayers {
        let is_known = |layer: &BannerLayer| {
            self.position(&layer.pattern).is_some() && self.knows_dye(&layer.dye)
        };
        let kept = layers.0.into_iter().filter(is_known);
        BannerLayers(kept.take(MAX_BANNER_LAYERS).collect())
    }

    /// The layers of a banner's stack.
    pub fn of_stack(&self, stack: &ItemStack) -> BannerLayers {
        match self.is_banner(stack.item) {
            true => self.known(BannerLayers::read_from(&stack.data)),
            false => BannerLayers::default(),
        }
    }
}

/// Numbers small enough to be copied with every slot: each layer's place among the
/// patterns and among the dyes.
pub type LayerPlaces = [Option<(u8, u8)>; MAX_BANNER_LAYERS];

fn layer_places(layers: &BannerLayers, banners: &Banners, dyes: &Dyes) -> LayerPlaces {
    let place = |layer: &BannerLayer| {
        let pattern = banners.position(&layer.pattern)?;
        let dye = dyes.iter().position(|dye| dye.id == layer.dye)?;
        Some((u8::try_from(pattern).ok()?, u8::try_from(dye).ok()?))
    };
    std::array::from_fn(|index| layers.0.get(index).and_then(place))
}

impl Content {
    /// Where the layers of a banner's stack are among the patterns and the dyes.
    pub fn stack_layers(&self, stack: &ItemStack) -> LayerPlaces {
        if stack.data.is_empty() {
            return LayerPlaces::default();
        }
        layer_places(&self.banners.of_stack(stack), &self.banners, &self.dyes)
    }

    /// « Red Cross », one line per layer of a banner.
    pub fn banner_stack_lines(&self, stack: &ItemStack, language: &str) -> Vec<String> {
        let line = |layer: &BannerLayer| {
            let tr = &self.translations;
            let color = tr.text(language, &layer.dye.translation_key("dye"));
            let key = layer.pattern.translation_key("banner-pattern");
            tr.text_with(language, &key, &[("color", color)])
        };
        self.banners.of_stack(stack).0.iter().map(line).collect()
    }
}
