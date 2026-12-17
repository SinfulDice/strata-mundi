//! The study table: one cell; studying what lies in it teaches the recipes making it and
//! reveals its statistics. Common items stay whole; rare ones (`consumed_by_study` in
//! `knowledge.ron`) are destroyed (D120).

use super::Game;
use super::crafting::CraftWindow;
use crate::loader::ColumnLoader;
use strata_core::content::{ItemId, RecipeId};
use strata_core::inventory::clear_empty;
use strata_protocol::commands::Feedback;
use strata_protocol::{CraftingView, ServerMessage, StudyView};

impl Game {
    /// The item in the open study table's cell.
    fn studied_item(&self) -> Option<ItemId> {
        let window = self.ecs.crafts.get(self.player).filter(|w| w.study)?;
        Some(window.grid.slots.slots.first()?.as_ref()?.item)
    }

    /// What studying `item` would teach.
    fn study_of(&self, item: ItemId) -> StudyView {
        let recipes: Vec<RecipeId> = (self.rules.recipes.making(item))
            .map(|(recipe, _)| recipe)
            .filter(|&recipe| !self.knows(recipe))
            .collect();
        let studied = self.studies().studied.contains(&item);
        let hidden = (self.rules.items().get(item)).is_some_and(|entry| entry.has_hidden_stats());
        // A rare item is only given up for a recipe: its numbers alone come by use.
        let consumed = self.rules.knowledge.consumed_by_study(item) && !recipes.is_empty();
        StudyView {
            recipes,
            stats: hidden && !self.all_stats_known() && !studied,
            consumed,
        }
    }

    pub(super) fn study_view(&self, window: &CraftWindow) -> CraftingView {
        let item = window.grid.slots.slots.first().and_then(|s| s.as_ref());
        CraftingView {
            side: window.grid.side,
            grid: window.grid.slots.clone(),
            result: None,
            hint: false,
            station: window.station,
            cuts: Vec::new(),
            chosen: None,
            cost: None,
            study: item.map(|stack| self.study_of(stack.item)),
        }
    }

    /// « Study »: the recipes and statistics revealed; a rare item that teaches a recipe
    /// is used up. Nothing
    /// happens (and nothing is destroyed) when there is nothing new to learn.
    pub(super) fn study(&mut self, loader: &ColumnLoader) {
        self.check_station(loader);
        let Some(item) = self.studied_item() else {
            return;
        };
        let view = self.study_of(item);
        if !view.reveals_anything() || !self.take_action() {
            return;
        }
        self.learn_recipes(&view.recipes);
        if view.stats && self.study_item(item) {
            self.studies_changed();
        }
        if view.consumed {
            self.destroy_studied();
        }
        let key = if view.consumed {
            "knowledge-study-destroyed"
        } else {
            "knowledge-study-done"
        };
        let notice = Feedback::ok(key, &[("names", self.item_key(item))]);
        self.messages.push(ServerMessage::Notice(notice));
        self.count("items_studied", 1);
        self.progress(strata_core::advancement::Event::Studied(item));
        self.craft_changed();
    }

    fn destroy_studied(&mut self) {
        if let Some(window) = self.ecs.crafts.get_mut(self.player)
            && let Some(cell) = window.grid.slots.slots.first_mut()
        {
            if let Some(stack) = cell.as_mut() {
                stack.count = stack.count.saturating_sub(1);
            }
            clear_empty(cell);
        }
    }
}
