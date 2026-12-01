//! Adventure mode: the blocks a player may still break or place, marked by two item tags
//! (`tags/adventure_breakable.ron`, `tags/adventure_placeable.ron`) that any pack can
//! add to. A block counts through its item (a lying log through the log).

use super::{BlockId, Content};
use crate::id::Identifier;

pub const ADVENTURE_BREAKABLE: &str = "adventure_breakable";
pub const ADVENTURE_PLACEABLE: &str = "adventure_placeable";

/// Per block: may it be broken, may it be placed, in adventure mode.
#[derive(Debug, Clone, Default)]
pub struct AdventureRights {
    breakable: Vec<bool>,
    placeable: Vec<bool>,
}

impl AdventureRights {
    pub fn new(content: &Content) -> Self {
        Self {
            breakable: tagged_blocks(content, ADVENTURE_BREAKABLE),
            placeable: tagged_blocks(content, ADVENTURE_PLACEABLE),
        }
    }

    pub fn may_break(&self, block: BlockId) -> bool {
        flag(&self.breakable, block)
    }

    pub fn may_place(&self, block: BlockId) -> bool {
        flag(&self.placeable, block)
    }
}

fn tagged_blocks(content: &Content, tag: &'static str) -> Vec<bool> {
    let tag = Identifier::builtin("strata", tag);
    let items = content.tags.get(&tag).unwrap_or_default();
    content
        .blocks
        .iter()
        .map(|(block, _, _)| {
            let item = content
                .block_name(block)
                .and_then(|id| content.items.key(id));
            item.is_some_and(|item| items.contains(&item))
        })
        .collect()
}

fn flag(flags: &[bool], block: BlockId) -> bool {
    flags.get(usize::from(block.0)).copied().unwrap_or(false)
}
