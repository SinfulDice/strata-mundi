//! What the rest of the game asks of the content.

use super::*;

/// The benches blocks open.
pub(super) fn bench_stations(
    blocks: &Registry<BlockId, Block>,
) -> std::collections::BTreeSet<Identifier> {
    (blocks.iter())
        .filter_map(|(_, _, block)| match &block.station {
            Some(StationDef::Bench(bench)) => Some(bench.clone()),
            _ => None,
        })
        .collect()
}

/// Identifier of the empty block, always `BlockId::AIR`.
pub fn air_id() -> Identifier {
    Identifier::builtin("strata", "air")
}

impl Content {
    /// Translated name of an item (a block's item has the block's name).
    pub fn item_name(&self, item: ItemId, language: &str) -> String {
        let Some(id) = self.items.identifier(item) else {
            return String::new();
        };
        let kind = match self.items.get(item).map(|i| i.kind) {
            Some(ItemKind::Block(_)) => "block",
            _ => "item",
        };
        self.translations.text(language, &id.translation_key(kind))
    }

    /// What breaking `block` rolls: its table, or the block itself.
    pub fn block_loot(&self, block: BlockId) -> Option<&LootTable> {
        let name = self.blocks.get(block)?.loot.as_ref()?;
        self.loot_tables.get(name)
    }

    /// What a creature leaves behind rolls.
    pub fn entity_loot(&self, kind: EntityTypeId) -> Option<&LootTable> {
        self.loot_tables
            .get(self.entities.get(kind)?.loot.as_ref()?)
    }

    /// Tool kinds named by blocks, items and loot tables (each has a translated name).
    pub fn tool_kinds(&self) -> Vec<&Identifier> {
        let blocks = self.blocks.iter().filter_map(|(_, _, b)| b.tool.as_ref());
        let items = self.items.iter().filter_map(|(_, _, i)| i.tool.as_ref());
        let mut kinds: Vec<&Identifier> = blocks
            .map(|tool| &tool.kind)
            .chain(items.flat_map(|tool| &tool.kinds))
            .chain(self.loot_tables.values().flat_map(LootTable::tool_kinds))
            .chain(
                self.livestock
                    .values()
                    .filter_map(|l| Some(&l.coat.as_ref()?.tool)),
            )
            .collect();
        kinds.sort();
        kinds.dedup();
        kinds
    }

    /// The day cycle of `dimension` (the default one if its pack defines none).
    pub fn day_cycle(&self, dimension: &DimensionId) -> DayCycle {
        self.days.get(&dimension.0).copied().unwrap_or_default()
    }

    pub fn sky(&self, dimension: &DimensionId) -> Sky {
        self.skies
            .get(&dimension.0)
            .cloned()
            .unwrap_or_else(Sky::fallback)
    }

    /// What a flower pot takes (tag `strata:potted_plants`).
    pub fn potted_plants(&self) -> &[ItemId] {
        let tag = Identifier::builtin("strata", "potted_plants");
        self.tags.get(&tag).unwrap_or_default()
    }

    /// Identifier naming `block` in the interface: lying logs are called like upright ones.
    pub fn block_name(&self, block: BlockId) -> Option<&Identifier> {
        let family = self.blocks.get(block)?.family(block);
        self.blocks.identifier(family)
    }
}
