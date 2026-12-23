//! What the client looks up about each block, by its id.

use std::sync::Arc;
use strata_core::content::{
    AdventureRights, BlockId, Content, HitShape, ItemId, ItemKind, ToolDef,
};
use strata_core::physics::{Climb, LiquidCell};
use strata_core::shape::Shape;
use strata_core::updates::UpdateRules;

/// Block lookups the interaction code needs, built once from the content.
pub struct BlockInfo {
    pub content: Arc<Content>,
    /// What each block stops bodies with.
    shapes: Vec<Shape>,
    hit_boxes: Vec<Option<HitShape>>,
    items: Vec<Option<ItemId>>,
    liquids: Vec<Option<LiquidCell>>,
    climbs: Vec<Option<Climb>>,
    sources: Vec<bool>,
    /// Which blocks need support, to predict placements as the server judges them.
    pub updates: UpdateRules,
    /// What adventure mode may break and place.
    pub(super) adventure: AdventureRights,
}

impl BlockInfo {
    pub fn new(content: Arc<Content>) -> Self {
        let shapes = content.barriers();
        let hit_boxes = content
            .blocks
            .iter()
            .map(|(_, _, block)| block.hit_box())
            .collect();
        let items = content
            .blocks
            .iter()
            .map(|(key, _, _)| content.block_name(key).and_then(|id| content.items.key(id)))
            .collect();
        let liquids = content.liquids();
        let climbs = content.climbs();
        let sources = content
            .blocks
            .iter()
            .map(|(key, _, block)| block.fluid.is_some_and(|state| state.source == key))
            .collect();
        Self {
            updates: UpdateRules::new(&content),
            adventure: AdventureRights::new(&content),
            content,
            shapes,
            hit_boxes,
            items,
            liquids,
            climbs,
            sources,
        }
    }

    pub fn is_solid(&self, block: BlockId) -> bool {
        !self.shape(block).is_empty()
    }

    /// What the block stops bodies with.
    pub fn shape(&self, block: BlockId) -> Shape {
        (self.shapes.get(usize::from(block.0)))
            .copied()
            .unwrap_or(Shape::Empty)
    }

    pub fn hit_box(&self, block: BlockId) -> Option<HitShape> {
        self.hit_boxes.get(usize::from(block.0)).copied().flatten()
    }

    pub fn climb(&self, block: BlockId) -> Option<Climb> {
        *self.climbs.get(usize::from(block.0))?
    }

    /// Containers, work stations, furnaces, places to sleep, doors, chairs, signs… : right
    /// click uses them.
    pub fn is_usable(&self, block: BlockId) -> bool {
        let bed = self.content.beds.get(block).is_some();
        self.content.blocks.get(block).is_some_and(|def| {
            bed || def.sleeping_spot.is_some()
                || def.container.is_some()
                || def.station.is_some()
                || def.furnace.is_some()
                || def.form.is_some_and(|form| form.kind.is_used())
        })
    }

    /// Whether `block` is a grill that cooks `held` (laid on it with a right click).
    pub fn grills(&self, block: BlockId, held: Option<ItemId>) -> bool {
        let cooking = &self.content.cooking;
        let grill = cooking.grill(block);
        held.zip(grill)
            .is_some_and(|(item, grill)| cooking.grilled(grill, item).is_some())
    }

    pub fn liquid(&self, block: BlockId) -> Option<LiquidCell> {
        self.liquids.get(usize::from(block.0)).copied().flatten()
    }

    /// What an empty bucket can aim at: a liquid source counts as a full block.
    pub(super) fn bucket_hit_box(&self, block: BlockId) -> Option<HitShape> {
        let source = self.sources.get(usize::from(block.0)) == Some(&true);
        if source {
            Some(HitShape::FULL)
        } else {
            self.hit_box(block)
        }
    }

    /// Boats go on liquids too: any liquid counts as a full block.
    pub(super) fn boat_hit_box(&self, block: BlockId) -> Option<HitShape> {
        match self.liquid(block) {
            Some(_) => Some(HitShape::FULL),
            None => self.hit_box(block),
        }
    }

    pub fn item_of(&self, block: BlockId) -> Option<ItemId> {
        self.items.get(usize::from(block.0)).copied().flatten()
    }

    /// Ticks of hitting that break `block` with the `held` tool (`None`: never).
    pub fn break_ticks(&self, block: BlockId, held: Option<&ToolDef>) -> Option<u32> {
        self.content.blocks.get(block)?.break_ticks(held)
    }

    pub fn block_of(&self, item: ItemId) -> Option<BlockId> {
        match self.content.items.get(item)?.kind {
            ItemKind::Block(block) => Some(block),
            ItemKind::Flat(_) => None,
        }
    }
}
