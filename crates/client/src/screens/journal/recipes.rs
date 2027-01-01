//! The journal's recipe book: only the recipes learnt, a search, « can be made now »;
//! while a crafting grid is open, a second click on a recipe (or « Lay ») asks the server
//! to lay it with the inventory's items.

use super::{JournalModel, VISIBLE_ROWS};
use crate::ui::ListRow;
use std::collections::{HashMap, HashSet};
use strata_core::content::{ItemId, RecipeId};
use strata_core::crafting::{Ingredient, MAX_GRID, Recipe, can_make, counts};
use strata_core::id::Identifier;
use strata_core::inventory::{HOTBAR, MAIN};
use strata_protocol::InventoryRequest;

/// The filtered list, rebuilt only when what it depends on changes.
#[derive(Debug, Default)]
pub(super) struct ListCache {
    key: Option<ListKey>,
    /// Recipes shown, by name, each with whether it can be made now.
    pub(super) entries: Vec<(RecipeId, bool)>,
}

#[derive(Debug, Clone, PartialEq)]
struct ListKey {
    search: String,
    craftable: bool,
    language: String,
    /// Items the player could use, sorted.
    available: Vec<(ItemId, u32)>,
    known: (usize, bool),
}

impl JournalModel<'_> {
    /// What the player could use: the inventory and the grid (it goes back first).
    fn available(&self) -> HashMap<ItemId, u32> {
        let inventory = self.inventory.as_deref();
        let slots = HOTBAR
            .chain(MAIN)
            .filter_map(|index| inventory?.stack(index));
        let grid = self
            .crafting
            .into_iter()
            .flat_map(|c| c.view.grid.slots.iter().flatten());
        counts(slots.chain(grid))
    }

    pub(super) fn refresh_recipes(&mut self) {
        let Some(crafting) = self.crafting else {
            self.state.list = ListCache::default();
            return;
        };
        let mut available = self.available();
        let mut sorted: Vec<(ItemId, u32)> = available.iter().map(|(&i, &c)| (i, c)).collect();
        sorted.sort();
        let key = ListKey {
            search: self.state.search.clone(),
            craftable: self.state.craftable,
            language: self.language.to_owned(),
            available: sorted,
            known: (crafting.known_count(), crafting.all_known),
        };
        if self.state.list.key.as_ref() == Some(&key) {
            return;
        }
        let query = key.search.to_lowercase();
        let mut found: Vec<(String, RecipeId, bool)> = Vec::new();
        for (id, _, recipe) in self.content.recipes.iter() {
            if !crafting.knows(id) {
                continue;
            }
            let name = self.name(recipe.result);
            if !query.is_empty() && !name.to_lowercase().contains(&query) {
                continue;
            }
            let makeable = can_make(recipe, &mut available);
            if makeable || !self.state.craftable {
                found.push((name, id, makeable));
            }
        }
        found.sort();
        if query.is_empty() {
            self.gather_groups(&mut found);
        }
        self.state.list = ListCache {
            key: Some(key),
            entries: found.into_iter().map(|(_, id, can)| (id, can)).collect(),
        };
        let max = self.state.list.entries.len().saturating_sub(VISIBLE_ROWS);
        self.state.scroll = self.state.scroll.min(max);
    }

    /// The same form of every material takes one line, but for those that can be made now
    /// (a search shows them all).
    fn gather_groups(&self, found: &mut Vec<(String, RecipeId, bool)>) {
        let group = |id: RecipeId| self.content.recipes.get(id)?.group.as_ref();
        let mut shown: HashSet<&Identifier> = (found.iter())
            .filter(|(_, _, makeable)| *makeable)
            .filter_map(|&(_, id, _)| group(id))
            .collect();
        found.retain(|&(_, id, makeable)| {
            makeable || group(id).is_none_or(|group| shown.insert(group))
        });
    }

    fn ingredient_name(&self, ingredient: &Ingredient) -> String {
        match (&ingredient.tag, ingredient.items().first()) {
            (Some(tag), _) => self.tr(&tag.translation_key("tag")),
            (None, Some(&item)) => self.name(item),
            (None, None) => String::new(),
        }
    }

    /// « 4 × any planks, 1 × Stick », in the order of first use.
    pub(super) fn ingredients_text(&self, recipe: &Recipe) -> String {
        let mut parts: Vec<(String, u32)> = Vec::new();
        for ingredient in recipe.ingredients() {
            let name = self.ingredient_name(ingredient);
            match parts.iter_mut().find(|(n, _)| *n == name) {
                Some((_, count)) => *count += 1,
                None => parts.push((name, 1)),
            }
        }
        let parts: Vec<String> = parts
            .into_iter()
            .map(|(name, count)| {
                self.tr_with(
                    "ui-journal-ingredient",
                    &[("count", count.to_string()), ("name", name)],
                )
            })
            .collect();
        parts.join(&self.tr("ui-journal-separator"))
    }

    /// Side of the grid the recipes go into (the inventory's unless a table is open).
    fn grid_side(&self) -> usize {
        self.crafting.map_or(
            usize::from(strata_core::inventory::CraftGrid::INVENTORY),
            |c| usize::from(c.view.side),
        )
    }

    pub(super) fn recipe_row(&self, id: RecipeId, makeable: bool) -> Option<ListRow> {
        let recipe = self.content.recipes.get(id)?;
        let title = match recipe.count {
            1 => self.name(recipe.result),
            count => self.tr_with(
                "ui-journal-result",
                &[
                    ("item", self.name(recipe.result)),
                    ("count", count.to_string()),
                ],
            ),
        };
        let detail = match (recipe.grid_size() > self.grid_side(), makeable) {
            (true, _) => self.tr("ui-journal-needs-table"),
            (false, true) => self.tr("ui-journal-can-make"),
            (false, false) => self.tr("ui-journal-missing"),
        };
        Some(ListRow {
            title,
            detail,
            icon: None,
            item: Some(recipe.result),
            unknown: false,
            dim: !makeable,
            badges: Vec::new(),
        })
    }

    pub(super) fn selected_recipe(&self) -> Option<&Recipe> {
        self.content.recipes.get(self.state.selected?)
    }

    /// The selected recipe laid in a 3×3 grid (a tag shows its first item).
    pub(super) fn pattern(&self) -> Vec<Option<ItemId>> {
        let mut cells = vec![None; MAX_GRID * MAX_GRID];
        if let Some(recipe) = self.selected_recipe() {
            for (cell, ingredient) in recipe.cells_in(MAX_GRID) {
                cells[cell] = ingredient.items().first().copied();
            }
        }
        cells
    }

    pub(super) fn fill(&mut self, all: bool) {
        let Some(recipe) = self.state.selected.filter(|_| self.state.for_grid) else {
            return;
        };
        if let Some(inventory) = self.inventory.as_deref_mut() {
            inventory.request(InventoryRequest::FillRecipe { recipe, all });
            self.effects.push(super::Effect::Pop);
        }
    }

    pub(super) fn recipe_detail(&self) -> String {
        match self.selected_recipe() {
            Some(recipe) => self.ingredients_text(recipe),
            None if self.state.list.entries.is_empty() => self.tr("ui-journal-empty"),
            None => self.tr("ui-journal-choose"),
        }
    }

    /// A click on the recipe list: selects, and a second click lays it.
    pub(super) fn pick_recipe(&mut self, index: usize) {
        let Some(&(recipe, _)) = self.state.list.entries.get(self.state.scroll + index) else {
            return;
        };
        if self.state.selected == Some(recipe) {
            self.fill(false);
        }
        self.state.selected = Some(recipe);
    }
}
