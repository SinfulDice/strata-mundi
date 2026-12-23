//! What the world gives as it is: every natural block, the item it drops, and the time to
//! find and break one with the tools at hand.

use crate::loot;
use crate::mining::World;
use std::collections::{BTreeMap, BTreeSet};
use strata_core::content::{BlockId, ItemId, ToolDef};
use strata_worldgen::Feature;

/// The quickest way to get an item from the world.
#[derive(Debug, Clone, PartialEq)]
pub struct Source {
    pub block: BlockId,
    /// The tool in hand (`None`: bare hands).
    pub tool: Option<ItemId>,
    /// Items per block broken.
    pub drops: f64,
    /// Seconds to aim at one and break it.
    pub breaking: f64,
    /// Seconds to find one.
    pub finding: f64,
}

impl Source {
    pub fn seconds(&self) -> f64 {
        (self.breaking + self.finding) / self.drops
    }
}

impl World<'_> {
    /// Every item natural blocks give with bare hands or one of `tools`.
    pub fn sources(&self, tools: &[ItemId]) -> BTreeMap<ItemId, Source> {
        let mut best: BTreeMap<ItemId, Source> = BTreeMap::new();
        let hands = std::iter::once(None).chain(tools.iter().copied().map(Some));
        for (block, tool) in self
            .natural_blocks()
            .into_iter()
            .flat_map(|b| hands.clone().map(move |tool| (b, tool)))
        {
            for (item, source) in self.harvest(block, tool) {
                let quicker = |known: &Source| source.seconds() < known.seconds() - 1e-9;
                if best.get(&item).is_none_or(quicker) {
                    best.insert(item, source);
                }
            }
        }
        best
    }

    /// The items of one block with one tool.
    pub fn harvest(&self, block: BlockId, tool: Option<ItemId>) -> Vec<(ItemId, Source)> {
        let items = &self.game.content.items;
        let held: Option<&ToolDef> = tool.and_then(|t| items.get(t)?.tool.as_ref());
        let Some(breaking) = self.harvest_seconds(block, held) else {
            return Vec::new();
        };
        let ore = self.ores.iter().find(|ore| ore.blocks.contains(&block));
        let finding = match (ore, held) {
            (Some(ore), Some(held)) => match self.ore_seconds(ore, held) {
                Some(seconds) => (seconds - breaking).max(0.0),
                None => return Vec::new(),
            },
            // No ore gives anything to bare hands.
            (Some(_), None) => return Vec::new(),
            (None, _) => self.finding(block),
        };
        let own = self.game.block_item(block);
        loot::expected(&self.game.loot(block), own, held)
            .into_iter()
            .map(|(item, drops)| {
                let source = Source {
                    block,
                    tool,
                    drops,
                    breaking,
                    finding,
                };
                (item, source)
            })
            .collect()
    }

    /// Seconds on foot until such a block is in sight, from how many each column holds. A
    /// block the survey never met counts as if it had met one.
    fn finding(&self, block: BlockId) -> f64 {
        let one = 1.0 / self.survey.columns.max(1) as f64;
        let per_square = self.survey.density(block).max(one) / 256.0;
        1.0 / (per_square * self.player.walk * self.player.sight)
    }

    /// Blocks the generator may place, seen by the survey or not.
    pub fn natural_blocks(&self) -> BTreeSet<BlockId> {
        let worldgen = &self.game.worldgen;
        let mut blocks: BTreeSet<BlockId> = self.survey.blocks.keys().copied().collect();
        for feature in &worldgen.features {
            blocks.extend(feature.surface_blocks());
            match feature {
                Feature::Ore {
                    block, deep_block, ..
                } => blocks.extend([Some(*block), *deep_block].into_iter().flatten()),
                Feature::Deposit(deposit) => {
                    blocks.extend([deposit.filler, deposit.deep_filler]);
                }
                Feature::Tree(_) | Feature::Pillar { .. } | Feature::Plants(_) => {}
            }
        }
        // Lava meeting water: obsidian and its like, as rare as what the survey misses.
        for fluid in self.game.content.fluids.values() {
            blocks.extend(fluid.hardens.iter().flat_map(|h| [h.source, h.flowing]));
        }
        for biome in worldgen.biomes() {
            blocks.extend([biome.surface, biome.subsurface, biome.underwater]);
            blocks.extend(biome.peaks.iter().map(|(_, block)| *block));
        }
        blocks
    }
}
