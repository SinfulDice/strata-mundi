//! Tables built once from the content for `BlockRules`.

use std::collections::HashMap;
use strata_core::content::{BlockId, Content, EntityTypeId, ItemId, ItemKind, XpOrbDef};

/// Variants (a log lying down, a slab on top) give back the item of their first block.
pub(super) fn block_items(content: &Content) -> Vec<Option<ItemId>> {
    let items: HashMap<BlockId, ItemId> = (content.items.iter())
        .filter_map(|(item, _, entry)| match entry.kind {
            ItemKind::Block(block) => Some((block, item)),
            ItemKind::Flat(_) => None,
        })
        .collect();
    (content.blocks.iter())
        .map(|(id, _, block)| {
            let own = items.get(&id);
            own.or_else(|| items.get(&block.family(id))).copied()
        })
        .collect()
}

pub(super) fn xp_orb_entity(content: &Content) -> Option<(EntityTypeId, XpOrbDef)> {
    content
        .entities
        .iter()
        .find_map(|(id, _, entity)| Some((id, entity.xp_orb?)))
}
