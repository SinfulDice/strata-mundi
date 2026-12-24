//! What worn items look like (`worn_looks/<name>.ron`): for each item, the rigs drawn over
//! the model of who wears it. One item may name rigs for several models: the body of the
//! player, their arms in their own view, a monster. Only looks: resource packs may change
//! them.

use super::equip_slot::EquipSlot;
use super::item::Item;
use super::registry::{ItemId, Registry, RigId, SkinId};
use crate::id::Identifier;
use crate::pack::{Claims, PackError, PackSet, Ranked, Sourced};
use crate::rig::Rig;
use crate::texture::RgbaImage;
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, HashMap};

/// Items sharing a skin: a set of armour, a family of backpacks.
#[derive(Debug, Clone, Default, Deserialize)]
#[serde(rename = "WornLook", default, deny_unknown_fields)]
pub struct WornLookDef {
    /// Instead of the skin of each rig: the same armour in another metal.
    pub skin: Option<Identifier>,
    /// Instead of `skin` for some of the rigs, by rig.
    pub skins: BTreeMap<Identifier, Identifier>,
    /// The rigs of each item, the first against the body. They replace what earlier packs
    /// gave it, but only on the models they are made for; an empty list hides it on all.
    pub items: BTreeMap<Identifier, Vec<Identifier>>,
    /// Rigs left out while something shows in one of these slots: a cloak under a
    /// backpack.
    pub unless: BTreeMap<Identifier, Vec<EquipSlot>>,
}

/// One rig of the look of an item, by name: numbers change when packs are read again.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct WornLayer {
    pub rig: Identifier,
    pub skin: Option<Identifier>,
    /// The skin a dye colours (`dyeing/`), if it takes one.
    pub dyed: Option<Identifier>,
    unless: Vec<EquipSlot>,
}

/// An item as others see it.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct SeenItem {
    pub item: ItemId,
    /// The colour it was dyed (sRGB).
    pub tint: Option<[u8; 3]>,
}

impl From<ItemId> for SeenItem {
    fn from(item: ItemId) -> Self {
        Self { item, tint: None }
    }
}

/// What each item shows over each model.
#[derive(Debug, Clone, Default)]
pub struct WornLooks {
    items: HashMap<(ItemId, RigId), Vec<WornLayer>>,
}

pub(super) struct Models<'a> {
    pub items: &'a Registry<ItemId, Item>,
    pub rigs: &'a Registry<RigId, Rig>,
    pub skins: &'a Registry<SkinId, RgbaImage>,
}

type ByModel = BTreeMap<RigId, Vec<WornLayer>>;

impl WornLooks {
    /// An item with a mistake keeps what earlier packs gave it.
    pub(super) fn load(packs: &PackSet, models: &Models<'_>, errors: &mut Vec<PackError>) -> Self {
        let mut looks = Self::default();
        let mut claims = Claims::default();
        for Ranked { rank, entry, .. } in packs.ranked::<WornLookDef>("worn_looks", errors) {
            let Sourced { value, source } = entry;
            let strays = (value.strays()).map(|rig| {
                let message = format!("`{rig}` is worn by none of the `items` of this file");
                PackError::invalid(&source, message)
            });
            errors.extend(strays);
            for (name, rigs) in &value.items {
                let (item, layers) = match value.layers(name, rigs, models) {
                    Ok(found) => found,
                    Err(message) => {
                        errors.push(PackError::invalid(&source, message));
                        continue;
                    }
                };
                if rigs.is_empty() {
                    looks.items.retain(|(known, _), _| *known != item);
                }
                for (over, layers) in layers {
                    let model = models.rigs.identifier(over);
                    let what = model.map_or_else(String::new, |id| format!("`{name}` over `{id}`"));
                    claims.claim(rank, what, &source, errors);
                    looks.items.insert((item, over), layers);
                }
            }
        }
        looks
    }

    pub(super) fn layers_mut(&mut self, item: ItemId) -> impl Iterator<Item = &mut WornLayer> {
        let looks = self.items.iter_mut();
        looks
            .filter(move |((known, _), _)| *known == item)
            .flat_map(|(_, layers)| layers)
    }

    /// What `worn` shows on the model `over`, in order, with its tint; an item without a
    /// look for it shows nothing.
    pub fn over<'a>(
        &'a self,
        worn: &'a [(EquipSlot, SeenItem)],
        over: RigId,
    ) -> impl Iterator<Item = (&'a WornLayer, Option<[u8; 3]>)> {
        let look = move |seen: &SeenItem| self.items.get(&(seen.item, over));
        let layers = worn.iter().flat_map(move |(_, seen)| {
            let layers = look(seen).into_iter().flatten();
            layers.map(|layer| (layer, seen.tint))
        });
        layers.filter(move |(layer, _)| {
            let covers = |(slot, seen): &(EquipSlot, SeenItem)| {
                layer.unless.contains(slot) && look(seen).is_some()
            };
            !worn.iter().any(covers)
        })
    }
}

impl WornLookDef {
    /// Rigs named by `skins` and `unless` that no item has.
    fn strays(&self) -> impl Iterator<Item = &Identifier> {
        let named = self.skins.keys().chain(self.unless.keys());
        named.filter(|rig| !self.items.values().any(|rigs| rigs.contains(rig)))
    }

    fn layers(
        &self,
        name: &Identifier,
        rigs: &[Identifier],
        models: &Models<'_>,
    ) -> Result<(ItemId, ByModel), String> {
        let item = models.items.key(name);
        let item = item.ok_or_else(|| format!("unknown item `{name}`"))?;
        let mut layers = ByModel::new();
        for rig in rigs {
            let (over, layer) = self.layer(rig, models)?;
            layers.entry(over).or_default().push(layer);
        }
        Ok((item, layers))
    }

    /// A rig, and the model it is made for.
    fn layer(&self, name: &Identifier, models: &Models<'_>) -> Result<(RigId, WornLayer), String> {
        let rig = models.rigs.by_identifier(name);
        let rig = rig.ok_or_else(|| format!("unknown rig `{name}`"))?;
        let over = rig.over;
        let over = over.ok_or_else(|| format!("rig `{name}` is not worn `over` another"))?;
        let skin = self.skins.get(name).or(self.skin.as_ref());
        if let Some(skin) = skin {
            let image = models.skins.by_identifier(skin);
            let image = image.ok_or_else(|| format!("unknown skin `{skin}`"))?;
            if rig.skin_factor(image).is_none() {
                return Err(format!("skin `{skin}` does not fit rig `{name}`"));
            }
        }
        let layer = WornLayer {
            rig: name.clone(),
            skin: skin.cloned(),
            dyed: None,
            unless: self.unless.get(name).cloned().unwrap_or_default(),
        };
        Ok((over, layer))
    }
}

#[cfg(test)]
#[path = "worn_look_tests.rs"]
mod tests;
