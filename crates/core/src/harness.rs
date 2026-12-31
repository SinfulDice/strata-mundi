//! What a creature wears (`harnesses/<name>.ron`): a saddle, armour, a collar, saddlebags.
//! `mount` of a species says which places it has and which one must be filled to ride it;
//! `wears` those of a companion.

use crate::content::{ItemId, RigId, SkinId};
use crate::crafting::Names;
use crate::id::Identifier;
use crate::inventory::{Container, ItemStack, SlotPolicy};
use crate::pack::{PackError, PackSet, Sourced};
use crate::upgrade::{Effect, ItemStatDef, bounded};
use serde::Deserialize;
use std::collections::BTreeMap;
use std::ops::Range;

/// Most slots saddlebags may have.
pub const MAX_LOAD: u16 = 54;

#[derive(Debug, Clone, Deserialize)]
#[serde(rename = "Harness", deny_unknown_fields)]
struct HarnessDef {
    item: Identifier,
    place: Identifier,
    #[serde(default)]
    protection: u16,
    #[serde(default)]
    effects: Vec<Effect>,
    #[serde(default)]
    storage: u16,
    #[serde(default)]
    worn: Vec<HarnessLook>,
}

/// A model drawn over a mount: that made for its own model (`over`) is the one shown.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(rename = "Look", deny_unknown_fields)]
pub struct HarnessLook {
    pub rig: Identifier,
    #[serde(default)]
    pub skin: Option<Identifier>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Harness {
    pub place: Identifier,
    /// As for a player's armour.
    pub protection: u16,
    /// Stats of `companion_gear` it changes.
    pub effects: Vec<Effect>,
    /// Slots it gives.
    pub storage: u16,
    pub worn: Vec<HarnessLook>,
}

pub type Harnesses = BTreeMap<ItemId, Harness>;

pub(crate) fn load_harnesses(
    packs: &PackSet,
    (names, stats): (&Names<'_>, &BTreeMap<Identifier, ItemStatDef>),
    (rigs, skins): (
        impl Fn(&Identifier) -> Option<RigId>,
        impl Fn(&Identifier) -> Option<SkinId>,
    ),
    errors: &mut Vec<PackError>,
) -> Harnesses {
    let mut found = Harnesses::new();
    for (_, Sourced { value, source }) in packs.layered::<HarnessDef>("harnesses", errors) {
        let mut wrong = |message: String| errors.push(PackError::invalid(&source, message));
        let Some(item) = names.items.key(&value.item) else {
            wrong(format!("unknown item `{}`", value.item));
            continue;
        };
        if value.storage > MAX_LOAD {
            wrong(format!("storage: {MAX_LOAD} slots at most"));
        }
        for look in &value.worn {
            if rigs(&look.rig).is_none() {
                wrong(format!("unknown rig `{}`", look.rig));
            }
            if let Some(skin) = look.skin.as_ref().filter(|skin| skins(skin).is_none()) {
                wrong(format!("unknown skin `{skin}`"));
            }
        }
        let harness = Harness {
            place: value.place,
            protection: value.protection,
            effects: (value.effects.into_iter())
                .filter_map(|effect| bounded(effect, stats, &source, errors))
                .collect(),
            storage: value.storage.min(MAX_LOAD),
            worn: value.worn,
        };
        found.insert(item, harness);
    }
    found
}

/// The slots of a mount's screen: its load, then its places.
pub struct MountSlots<'a> {
    pub harnesses: &'a Harnesses,
    pub places: &'a [Identifier],
    pub load: usize,
}

impl MountSlots<'_> {
    fn place_of(&self, stack: &ItemStack) -> Option<usize> {
        let place = &self.harnesses.get(&stack.item)?.place;
        let index = self.places.iter().position(|other| other == place)?;
        Some(self.load + index)
    }
}

impl SlotPolicy for MountSlots<'_> {
    fn accepts(&self, _: &Container, index: usize, stack: &ItemStack) -> bool {
        index < self.load || self.place_of(stack) == Some(index)
    }

    fn route(&self, slots: &Container, stack: &ItemStack) -> Vec<usize> {
        let place = self.place_of(stack).filter(|&at| slots.get(at).is_none());
        match place {
            Some(place) => vec![place],
            None => (0..self.load.min(slots.len())).collect(),
        }
    }

    fn storage(&self) -> Option<Range<usize>> {
        Some(0..self.load)
    }
}
