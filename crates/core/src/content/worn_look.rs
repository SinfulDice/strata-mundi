//! What worn items look like (`worn_looks/<name>.ron`): for each item, the rigs drawn over
//! the model of who wears it. One item may name rigs for several models: the body of the
//! player, their arms in their own view, a monster. Only looks: resource packs may change
//! them.

use super::item::{EquipSlot, Item};
use super::registry::{ItemId, Registry, RigId, SkinId};
use crate::id::Identifier;
use crate::pack::{Claims, PackError, PackSet};
use crate::rig::Rig;
use crate::texture::RgbaImage;
use serde::Deserialize;
use std::collections::{BTreeMap, HashMap};

/// Items sharing a skin: a set of armour, a family of backpacks.
#[derive(Debug, Clone, Deserialize)]
#[serde(rename = "WornLook", deny_unknown_fields)]
pub struct WornLookDef {
    /// Instead of the skin of each rig: the same armour in another metal.
    #[serde(default)]
    pub skin: Option<Identifier>,
    /// The rigs of each item, the first against the body.
    pub items: BTreeMap<Identifier, Vec<Identifier>>,
    /// Rigs left out while something is worn in one of these slots: a cloak under a
    /// backpack.
    #[serde(default)]
    pub unless: BTreeMap<Identifier, Vec<EquipSlot>>,
}

/// One rig of the look of an item, by name: numbers change when packs are read again.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct WornLayer {
    pub rig: Identifier,
    pub skin: Option<Identifier>,
    /// The model it is made for.
    pub over: RigId,
    unless: Vec<EquipSlot>,
}

#[derive(Debug, Clone, Default)]
pub struct WornLooks {
    items: HashMap<ItemId, Vec<WornLayer>>,
}

pub(super) struct Models<'a> {
    pub items: &'a Registry<ItemId, Item>,
    pub rigs: &'a Registry<RigId, Rig>,
    pub skins: &'a Registry<SkinId, RgbaImage>,
}

impl WornLooks {
    pub(super) fn load(packs: &PackSet, models: &Models<'_>, errors: &mut Vec<PackError>) -> Self {
        let mut looks = Self::default();
        let mut claims = Claims::default();
        for (rank, look) in packs.ranked::<WornLookDef>("worn_looks", errors) {
            for (name, rigs) in &look.value.items {
                claims.claim(rank, format!("`{name}`"), &look.source, errors);
                let Some(item) = models.items.key(name) else {
                    let message = format!("unknown item `{name}`");
                    errors.push(PackError::invalid(&look.source, message));
                    continue;
                };
                let layers = rigs.iter().filter_map(|rig| {
                    let layer = look.value.layer(rig, models);
                    layer
                        .map_err(|message| errors.push(PackError::invalid(&look.source, message)))
                        .ok()
                });
                let layers = layers.collect();
                looks.items.insert(item, layers);
            }
        }
        looks
    }

    /// What `worn` shows on the model `over`, in order; an item without a look for it shows
    /// nothing.
    pub fn over<'a>(
        &'a self,
        worn: &'a [(EquipSlot, ItemId)],
        over: RigId,
    ) -> impl Iterator<Item = &'a WornLayer> {
        let layers = worn.iter().filter_map(|(_, item)| self.items.get(item));
        layers.flatten().filter(move |layer| {
            let covered = |slot| worn.iter().any(|(taken, _)| *taken == slot);
            layer.over == over && !layer.unless.iter().any(|&slot| covered(slot))
        })
    }
}

impl WornLookDef {
    fn layer(&self, name: &Identifier, models: &Models<'_>) -> Result<WornLayer, String> {
        let rig = models.rigs.by_identifier(name);
        let rig = rig.ok_or_else(|| format!("unknown rig `{name}`"))?;
        let over = rig.over;
        let over = over.ok_or_else(|| format!("rig `{name}` is not worn `over` another"))?;
        if let Some(skin) = &self.skin {
            let image = models.skins.by_identifier(skin);
            let image = image.ok_or_else(|| format!("unknown skin `{skin}`"))?;
            if rig.skin_factor(image).is_none() {
                return Err(format!("skin `{skin}` does not fit rig `{name}`"));
            }
        }
        Ok(WornLayer {
            rig: name.clone(),
            skin: self.skin.clone(),
            over,
            unless: self.unless.get(name).cloned().unwrap_or_default(),
        })
    }
}

#[cfg(test)]
#[path = "worn_look_tests.rs"]
mod tests;
