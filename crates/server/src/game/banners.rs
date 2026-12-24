//! Banners: their patterns go from the item to the block and back, and the banner loom
//! adds them. The client only names a pattern of the list; everything else is decided here.

use super::Game;
use super::crafting::CraftWindow;
use crate::loader::ColumnLoader;
use strata_core::advancement::{Event, Furnishing};
use strata_core::banner::BannerLayers;
use strata_core::content::{BlockId, ItemId};
use strata_core::coords::BlockPos;
use strata_core::crafting::{holds_gear, loom_choices, loom_result, take_loom};
use strata_core::dye_mix::DyeMix;
use strata_core::inventory::{Click, ItemData, ItemStack};
use strata_protocol::CraftingView;

impl Game {
    /// The patterns of the banner in hand, read before it is used up.
    pub(super) fn held_layers(&self) -> BannerLayers {
        (self.held_stack()).map_or_else(BannerLayers::default, |stack| {
            self.rules.banners.of_stack(stack)
        })
    }

    /// A banner just hung keeps the patterns its item had.
    pub(super) fn hang_layers(
        &mut self,
        loader: &ColumnLoader,
        pos: BlockPos,
        block: BlockId,
        layers: &BannerLayers,
    ) {
        if !layers.is_empty() && self.is_banner(block) {
            layers.write_to(&mut self.block_entities.at_or_new(pos).data);
            self.show(loader, pos);
        }
    }

    pub(super) fn is_banner(&self, block: BlockId) -> bool {
        (self.rules.form(block)).is_some_and(|form| form.banner().is_some())
    }

    /// Patterns of the banner about to be taken down at `pos`, kept for the item it
    /// leaves (`spawn_loot`).
    pub(super) fn keep_layers(&mut self, block: BlockId, pos: BlockPos, loot: &[(ItemId, u16)]) {
        let Some(item) = self.rules.block_item(block) else {
            return;
        };
        if !self.is_banner(block) || loot.iter().all(|(given, _)| *given != item) {
            return;
        }
        if let Some(entity) = self.block_entities.get(&pos) {
            self.torn.push((item, entity.data.clone()));
        }
    }

    /// The patterns waiting for a banner `item` being dropped.
    pub(super) fn torn_layers(&mut self, item: ItemId) -> Option<ItemData> {
        let index = self.torn.iter().position(|(torn, _)| *torn == item)?;
        Some(self.torn.swap_remove(index).1)
    }

    /// The colour a client gives a stack in creative: one the loom could have given.
    pub(super) fn dye_valid(&self, stack: &ItemStack) -> bool {
        let banners = &self.rules.banners;
        DyeMix::is_sound(&stack.data, |dye| {
            banners.is_gear(stack.item) && banners.knows_dye(dye)
        })
    }

    pub(super) fn loom_click(&mut self, loader: &ColumnLoader, click: Click) {
        let choice = self.ecs.crafts.get(self.player).and_then(|w| w.cut);
        let banners = std::sync::Arc::clone(&self.rules.banners);
        let grid = self.ecs.crafts.get(self.player).map(|w| &w.grid);
        let done = match grid.filter(|grid| holds_gear(&banners, grid)) {
            None => Some(Furnishing::DecorateBanner),
            Some(grid) => loom_result(&banners, grid, None)
                .filter(|dyed| !DyeMix::read_from(&dyed.data).is_empty())
                .map(|_| Furnishing::DyeGear),
        };
        let made = self.with_window(loader, |window, rules| {
            take_loom(window, &banners, choice, click, rules)
        });
        if let Some(done) = done.filter(|_| made > 0) {
            self.progress(Event::Furnished(done));
        }
    }

    /// A pattern named by the client: one of the list, while there is something to put
    /// it on.
    pub(super) fn choose_pattern(&mut self, choice: u16) {
        let banners = std::sync::Arc::clone(&self.rules.banners);
        let Some(window) = self.ecs.crafts.get_mut(self.player) else {
            return;
        };
        let offered = loom_choices(&banners, &window.grid);
        if window.loom && offered.iter().any(|(index, _)| *index == choice) {
            window.cut = Some(choice);
            self.craft_changed();
        }
    }

    pub(super) fn loom_view(&self, window: &CraftWindow) -> CraftingView {
        let banners = &self.rules.banners;
        let cuts: Vec<(u16, ItemStack)> = loom_choices(banners, &window.grid);
        CraftingView {
            side: window.grid.side,
            grid: window.grid.slots.clone(),
            result: loom_result(banners, &window.grid, window.cut),
            hint: false,
            station: window.station,
            cuts,
            chosen: window.cut,
            cost: None,
            study: None,
        }
    }
}
