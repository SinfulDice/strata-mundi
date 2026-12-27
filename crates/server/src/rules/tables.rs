//! Tables built once from the content for `BlockRules`.

use std::collections::{BTreeSet, HashMap};
use std::sync::Arc;
use strata_core::content::{BlockId, Content, EntityTypeId, Form, ItemId, ItemKind, XpOrbDef};

/// The first block of each painting, by size then by name.
pub(super) fn paintings(content: &Content) -> Arc<[Form]> {
    let mut found: Vec<_> = (content.blocks.iter())
        .filter_map(|(_, name, block)| {
            let form = block.form.filter(|form| form.state == 0)?;
            let (across, up) = form.painting()?.size;
            Some((across * up, name, form))
        })
        .collect();
    found.sort_by_key(|&(cells, name, _)| (cells, name));
    found.into_iter().map(|(_, _, form)| form).collect()
}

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

/// The species that matter to some mind, its own kin or another.
pub(super) fn heard(content: &Content) -> BTreeSet<EntityTypeId> {
    let minds = || {
        content
            .entities
            .iter()
            .filter_map(|(_, _, e)| e.mind.as_ref())
    };
    (content.entities.iter())
        .map(|(kind, _, _)| kind)
        .filter(|&kind| minds().any(|mind| mind.notices(kind)))
        .collect()
}
