//! What creatures give, eat and become, and the land that grows green again.

use std::collections::{BTreeMap, BTreeSet};
use std::sync::Arc;
use strata_core::content::{Content, EntityTypeId, ItemId, LootTable};
use strata_core::harness::Harnesses;
use strata_core::heads::Heads;
use strata_core::leash::Leashes;
use strata_core::livestock::{Herds, Livestock};
use strata_core::regrowth::Regrowths;

#[derive(Debug, Clone, Default)]
pub struct Husbandry {
    herds: Herds,
    loot: BTreeMap<EntityTypeId, LootTable>,
    /// What some creature eats.
    pub foods: BTreeSet<ItemId>,
    pub regrowths: Regrowths,
    pub heads: Arc<Heads>,
    pub leashes: Arc<Leashes>,
    pub harnesses: Arc<Harnesses>,
}

impl Husbandry {
    pub(super) fn new(content: &Content) -> Self {
        let herds = content.livestock.clone();
        let loot = content.entities.iter();
        Self {
            foods: (herds.values().flat_map(|kind| &kind.eats))
                .copied()
                .collect(),
            loot: loot
                .filter_map(|(kind, _, _)| Some((kind, content.entity_loot(kind)?.clone())))
                .collect(),
            leashes: Arc::new(content.leashes.clone()),
            harnesses: Arc::new(content.harnesses.clone()),
            regrowths: content.regrowths.clone(),
            heads: Arc::new(content.heads.clone()),
            herds,
        }
    }

    pub fn livestock(&self, kind: EntityTypeId) -> Option<&Livestock> {
        self.herds.get(&kind)
    }

    pub fn loot(&self, kind: EntityTypeId) -> Option<&LootTable> {
        self.loot.get(&kind)
    }
}
