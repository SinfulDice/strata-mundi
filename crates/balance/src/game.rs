//! The packs as the game loads them, and short names for what the tables show.

use anyhow::{Context, bail};
use std::path::Path;
use std::sync::Arc;
use strata_core::content::{BlockId, Content, ItemId, LootTable};
use strata_core::id::Identifier;
use strata_core::pack::PackSet;
use strata_worldgen::WorldgenContent;

/// The dimension v0.3 is played in.
pub const DIMENSION: &str = "strata:terra";

pub struct Game {
    pub packs: PackSet,
    pub content: Arc<Content>,
    pub worldgen: Arc<WorldgenContent>,
}

impl Game {
    /// Any pack problem stops the tool: numbers read from a broken pack mean nothing.
    pub fn load(assets: &Path) -> anyhow::Result<Self> {
        let mut errors = Vec::new();
        let packs = PackSet::discover(&assets.join("packs"), &mut errors);
        let (content, more) = Content::load(&packs, &PackSet::default());
        errors.extend(more);
        let dimension: Identifier = DIMENSION.parse()?;
        let worldgen = WorldgenContent::load(&packs, &content.blocks, &dimension, &mut errors);
        if !errors.is_empty() {
            let lines: Vec<String> = errors.iter().map(ToString::to_string).collect();
            bail!("the packs have errors:\n{}", lines.join("\n"));
        }
        Ok(Self {
            packs,
            content: Arc::new(content),
            worldgen: Arc::new(worldgen.with_context(|| format!("no dimension {DIMENSION}"))?),
        })
    }

    pub fn item_id(&self, item: ItemId) -> String {
        (self.content.items.identifier(item)).map_or_else(String::new, ToString::to_string)
    }

    pub fn block_id(&self, block: BlockId) -> String {
        (self.content.blocks.identifier(block)).map_or_else(String::new, ToString::to_string)
    }

    /// The item of `block`, or of the block standing for its family.
    pub fn block_item(&self, block: BlockId) -> Option<ItemId> {
        let blocks = &self.content.blocks;
        let item = |id| self.content.items.key(blocks.identifier(id)?);
        item(block).or_else(|| item(blocks.get(block)?.family(block)))
    }

    pub fn loot(&self, block: BlockId) -> LootTable {
        (self.content.block_loot(block).cloned()).unwrap_or_else(LootTable::itself)
    }
}
