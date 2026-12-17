//! `grills/<name>.ron`: blocks that cook what is laid on them with no fuel (the
//! campfire), a few items at once, more slowly than a furnace.

use super::{Cooking, CookingRecipe};
use crate::content::{Block, BlockId, ItemId, Registry};
use crate::id::Identifier;
use crate::pack::{PackError, PackSet, Sourced};
use serde::Deserialize;
use std::collections::BTreeMap;

#[derive(Debug, Clone, Deserialize)]
#[serde(rename = "Grill", deny_unknown_fields)]
struct GrillDef {
    blocks: Vec<Identifier>,
    /// Kinds of cooking recipes it takes (`strata:food`).
    kinds: Vec<Identifier>,
    /// Items cooking at once.
    slots: u8,
    /// Percent of a recipe's furnace time.
    #[serde(default = "hundred")]
    time: u16,
}

fn hundred() -> u16 {
    100
}

/// A grill, resolved.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Grill {
    pub kinds: Vec<Identifier>,
    pub slots: u8,
    pub time: u16,
}

impl Grill {
    /// Ticks `recipe` takes on this grill.
    pub fn cook_ticks(&self, recipe: &CookingRecipe) -> u32 {
        (recipe.time.saturating_mul(u32::from(self.time)) / 100).max(1)
    }
}

impl Cooking {
    pub fn grill(&self, block: BlockId) -> Option<&Grill> {
        self.grills.get(&block)
    }

    /// The recipe `grill` cooks `item` with, if any.
    pub fn grilled(&self, grill: &Grill, item: ItemId) -> Option<&CookingRecipe> {
        self.recipe_for(item, &grill.kinds)
            .filter(|_| !grill.kinds.is_empty())
    }
}

pub(super) fn load_grills(
    packs: &PackSet,
    blocks: &Registry<BlockId, Block>,
    errors: &mut Vec<PackError>,
) -> BTreeMap<BlockId, Grill> {
    let mut grills = BTreeMap::new();
    for (_, Sourced { value, source }) in packs.layered::<GrillDef>("grills", errors) {
        if value.slots == 0 || value.kinds.is_empty() {
            let message = "a grill needs a slot and a kind of recipe at least";
            errors.push(PackError::invalid(&source, message));
            continue;
        }
        let grill = Grill {
            kinds: value.kinds,
            slots: value.slots,
            time: value.time.max(1),
        };
        for name in &value.blocks {
            match blocks.key(name) {
                Some(block) => {
                    grills.insert(block, grill.clone());
                }
                None => errors.push(PackError::invalid(
                    &source,
                    format!("unknown block `{name}`"),
                )),
            }
        }
    }
    grills
}
