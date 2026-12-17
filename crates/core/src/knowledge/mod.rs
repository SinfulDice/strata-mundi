//! What a player knows of items: the statistics of an item (damage, protection, worn
//! effects, set bonuses) are hidden until it is studied — used often enough, its set
//! bonus reached, or put on a study table. Recipe pages teach recipes. The numbers come
//! from `knowledge.ron` and `recipe_pages/`.

mod load;

pub(crate) use load::{KnowledgeSources, load_knowledge};

use crate::content::{ItemId, RecipeId};
use std::collections::{BTreeMap, BTreeSet};

/// Uses before an item is understood, when neither the pack nor the item says.
pub const DEFAULT_USES: u16 = 20;
/// A worn piece counts one use per minute worn, by default.
pub const DEFAULT_WORN_TICKS: u32 = 1200;

/// The pack's rules of discovery, resolved.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct KnowledgeRules {
    /// Uses before an item's statistics show.
    pub uses_to_learn: u16,
    /// Items that need another number of uses.
    pub item_uses: BTreeMap<ItemId, u16>,
    /// Ticks worn that count as one use of a piece of armour or an accessory.
    pub worn_ticks_per_use: u32,
    /// Items that teach recipes when read, and the recipes.
    pub pages: BTreeMap<ItemId, Vec<RecipeId>>,
    /// Items a study table destroys to learn them (rare ones).
    pub consumed_by_study: BTreeSet<ItemId>,
}

impl Default for KnowledgeRules {
    fn default() -> Self {
        Self {
            uses_to_learn: DEFAULT_USES,
            item_uses: BTreeMap::new(),
            worn_ticks_per_use: DEFAULT_WORN_TICKS,
            pages: BTreeMap::new(),
            consumed_by_study: BTreeSet::new(),
        }
    }
}

impl KnowledgeRules {
    pub fn uses_needed(&self, item: ItemId) -> u16 {
        self.item_uses
            .get(&item)
            .copied()
            .unwrap_or(self.uses_to_learn)
            .max(1)
    }

    /// The recipes `item` teaches, if it is a recipe page.
    pub fn page(&self, item: ItemId) -> Option<&[RecipeId]> {
        self.pages.get(&item).map(Vec::as_slice)
    }

    pub fn consumed_by_study(&self, item: ItemId) -> bool {
        self.consumed_by_study.contains(&item)
    }
}

/// Which items' statistics show: those studied, or all of them (creative, world option).
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct ItemKnowledge {
    pub studied: BTreeSet<ItemId>,
    pub all: bool,
}

impl ItemKnowledge {
    pub fn stats_known(&self, item: ItemId) -> bool {
        self.all || self.studied.contains(&item)
    }
}

/// A player's studies: the items understood and the uses counted toward the others.
/// Counting stays on the server; only an item newly understood is told to the client.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Studies {
    pub studied: BTreeSet<ItemId>,
    pub uses: BTreeMap<ItemId, u16>,
}

impl Studies {
    /// `true` when `item` was not studied yet.
    pub fn study(&mut self, item: ItemId) -> bool {
        self.uses.remove(&item);
        self.studied.insert(item)
    }

    /// One more use of `item`; `true` when it makes the item understood.
    pub fn count_use(&mut self, item: ItemId, rules: &KnowledgeRules) -> bool {
        if self.studied.contains(&item) {
            return false;
        }
        let uses = self.uses.entry(item).or_default();
        *uses = uses.saturating_add(1);
        *uses >= rules.uses_needed(item) && self.study(item)
    }

    pub fn uses(&self, item: ItemId) -> u16 {
        self.uses.get(&item).copied().unwrap_or(0)
    }
}

#[cfg(test)]
mod tests;
