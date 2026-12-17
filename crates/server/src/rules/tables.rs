//! Tables built once from the content for `BlockRules`.

use strata_core::content::{Content, EntityTypeId, ItemId, ItemKind, XpOrbDef};

/// Turned variants (a log lying down) give back the item of the upright block.
pub(super) fn block_items(content: &Content) -> Vec<Option<ItemId>> {
    let mut items = vec![None; content.blocks.len()];
    for (item, _, entry) in content.items.iter() {
        if let ItemKind::Block(block) = entry.kind {
            let mut variants = vec![block];
            if let Some(entry) = content.blocks.get(block) {
                variants.extend(entry.orientation.iter().flat_map(|o| o.variants));
                variants.extend(
                    entry
                        .attachment
                        .iter()
                        .flat_map(|a| a.variants.into_iter().flatten()),
                );
                variants.extend(entry.facing.iter().flat_map(|f| f.variants.concat()));
            }
            for variant in variants {
                if let Some(slot) = items.get_mut(usize::from(variant.0)) {
                    *slot = Some(item);
                }
            }
        }
    }
    items
}

pub(super) fn xp_orb_entity(content: &Content) -> Option<(EntityTypeId, XpOrbDef)> {
    content
        .entities
        .iter()
        .find_map(|(id, _, entity)| Some((id, entity.xp_orb?)))
}
