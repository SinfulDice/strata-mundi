//! The journal: what the player has learnt. Sections: the recipe book, the items
//! studied, the bestiary (filled from v0.4), the heads found, the places known, the notes
//! read; the last tab opens the statistics. Quests (v0.7) and spells (v0.9) get their tab with their
//! version (D121).

mod heads;
mod messages;
mod notes;
mod recipes;

pub use notes::Place;

use super::menu::{Effect, Menu};
use super::worlds::edit;
use crate::crafting::ClientCrafting;
use crate::inventory::ClientInventory;
use crate::ui::{ListRow, ScreenModel};
use strata_core::content::{Content, ItemId, RecipeId};
use strata_core::id::Identifier;
use strata_core::knowledge::ItemKnowledge;

/// Rows of the recipe list visible at once (matches `journal.ron`).
pub const VISIBLE_ROWS: usize = 5;
/// Rows of the studied items visible at once (matches `journal.ron`).
pub const STUDIED_ROWS: usize = 6;
/// Rows of the notes visible at once (matches `journal.ron`).
pub const NOTE_ROWS: usize = 6;
/// Rows of the heads visible at once (matches `journal.ron`).
pub const HEAD_ROWS: usize = 6;
const MAX_SEARCH: usize = 32;

/// The tabs of the journal, before the statistics.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum JournalSection {
    #[default]
    Recipes,
    Studied,
    Bestiary,
    Heads,
    Places,
    Notes,
}

impl JournalSection {
    pub const ALL: [Self; 6] = [
        Self::Recipes,
        Self::Studied,
        Self::Bestiary,
        Self::Heads,
        Self::Places,
        Self::Notes,
    ];

    fn title_key(self) -> &'static str {
        match self {
            Self::Recipes => "ui-journal-recipes",
            Self::Studied => "ui-journal-studied",
            Self::Bestiary => "ui-journal-bestiary",
            Self::Heads => "ui-journal-heads",
            Self::Places => "ui-journal-places",
            Self::Notes => "ui-journal-messages",
        }
    }

    fn group(self) -> &'static str {
        match self {
            Self::Recipes => "recipes_section",
            Self::Studied => "studied_section",
            Self::Bestiary => "bestiary_section",
            Self::Heads => "heads_section",
            Self::Places => "places_section",
            Self::Notes => "notes_section",
        }
    }
}

#[derive(Debug, Default)]
pub struct JournalState {
    pub section: JournalSection,
    pub search: String,
    /// Only the recipes the inventory holds the ingredients of.
    pub craftable: bool,
    pub scroll: usize,
    pub selected: Option<RecipeId>,
    /// Opened from a crafting screen: a click lays the recipe in its grid.
    pub for_grid: bool,
    list: recipes::ListCache,
    studied: notes::StudiedCache,
    pub studied_scroll: usize,
    pub studied_selected: Option<ItemId>,
    pub heads_scroll: usize,
    pub notes_scroll: usize,
    pub note_selected: Option<Identifier>,
}

impl JournalState {
    /// Opened from a crafting screen.
    pub fn for_grid() -> Self {
        Self {
            for_grid: true,
            ..Self::default()
        }
    }

    pub fn at(section: JournalSection) -> Self {
        Self {
            section,
            ..Self::default()
        }
    }

    /// Opened on a note just read.
    pub fn at_note(note: Identifier, notes: &[Identifier]) -> Self {
        let at = notes.iter().position(|n| *n == note).unwrap_or(0);
        Self {
            section: JournalSection::Notes,
            notes_scroll: at.saturating_sub(NOTE_ROWS - 1),
            note_selected: Some(note),
            ..Self::default()
        }
    }
}

/// What the journal reads of the game.
pub struct JournalParts<'a> {
    pub inventory: Option<&'a mut ClientInventory>,
    pub crafting: Option<&'a ClientCrafting>,
    pub knowledge: &'a ItemKnowledge,
    /// The heads found.
    pub heads: &'a [Identifier],
    pub places: Vec<Place>,
    pub notes: &'a [Identifier],
}

pub struct JournalModel<'a> {
    state: &'a mut JournalState,
    inventory: Option<&'a mut ClientInventory>,
    crafting: Option<&'a ClientCrafting>,
    knowledge: &'a ItemKnowledge,
    heads: &'a [Identifier],
    places: Vec<Place>,
    notes: &'a [Identifier],
    content: &'a Content,
    language: &'a str,
    effects: &'a mut Vec<Effect>,
}

impl<'a> JournalModel<'a> {
    pub fn new(
        state: &'a mut JournalState,
        parts: JournalParts<'a>,
        content: &'a Content,
        language: &'a str,
        effects: &'a mut Vec<Effect>,
    ) -> Self {
        let mut model = Self {
            state,
            inventory: parts.inventory,
            crafting: parts.crafting,
            knowledge: parts.knowledge,
            heads: parts.heads,
            places: parts.places,
            notes: parts.notes,
            content,
            language,
            effects,
        };
        match model.state.section {
            JournalSection::Recipes => model.refresh_recipes(),
            JournalSection::Studied => model.refresh_studied(),
            _ => {}
        }
        model
    }

    fn tr(&self, key: &str) -> String {
        self.content.translations.text(self.language, key)
    }

    fn tr_with(&self, key: &str, args: &[(&str, String)]) -> String {
        self.content
            .translations
            .text_with(self.language, key, args)
    }

    fn name(&self, item: ItemId) -> String {
        self.content.item_name(item, self.language)
    }

    fn tooltip_of(&self, item: ItemId) -> String {
        let known = self.knowledge.stats_known(item);
        self.content.item_tooltip(item, self.language, known)
    }

    fn open(&mut self, section: JournalSection) {
        self.state.section = section;
        self.refresh_recipes();
        self.refresh_studied();
    }
}

impl ScreenModel for JournalModel<'_> {
    fn tabs(&self, _: &str) -> Vec<String> {
        let sections = JournalSection::ALL.iter().map(|s| self.tr(s.title_key()));
        // The last two tabs open the progress tree and the statistics screen.
        let screens = [
            self.tr("ui-journal-advancements"),
            self.tr("ui-statistics-title"),
        ];
        sections.chain(screens).collect()
    }

    fn selected(&self, id: &str) -> Option<usize> {
        match id {
            "tabs" => JournalSection::ALL
                .iter()
                .position(|&s| s == self.state.section),
            "list" => {
                let selected = self.state.selected?;
                let entries = &self.state.list.entries;
                let index = entries.iter().position(|&(r, _)| r == selected)?;
                index
                    .checked_sub(self.state.scroll)
                    .filter(|&i| i < VISIBLE_ROWS)
            }
            "studied" => {
                let selected = self.state.studied_selected?;
                let index = self
                    .state
                    .studied
                    .items
                    .iter()
                    .position(|&i| i == selected)?;
                (index.checked_sub(self.state.studied_scroll)).filter(|&i| i < STUDIED_ROWS)
            }
            "notes" => self.note_index(),
            _ => None,
        }
    }

    fn shown(&self, id: &str) -> bool {
        if let Some(section) = JournalSection::ALL.iter().find(|s| s.group() == id) {
            return *section == self.state.section;
        }
        match id {
            "fill_buttons" => self.state.for_grid && self.state.selected.is_some(),
            _ => true,
        }
    }

    fn rows(&self, id: &str) -> Vec<ListRow> {
        match id {
            "studied" => self.studied_rows(),
            "heads" => self.head_rows(),
            "places" => self.place_rows(),
            "notes" => self.note_rows(),
            _ => (self.state.list.entries.iter())
                .skip(self.state.scroll)
                .take(VISIBLE_ROWS)
                .filter_map(|&(id, makeable)| self.recipe_row(id, makeable))
                .collect(),
        }
    }

    fn items(&self, id: &str) -> Vec<Option<ItemId>> {
        match id {
            "pattern" => self.pattern(),
            "result" => vec![self.selected_recipe().map(|r| r.result)],
            _ => Vec::new(),
        }
    }

    fn text(&self, id: &str) -> Option<String> {
        match id {
            "search" => Some(self.state.search.clone()),
            "craftable" => Some(self.tr_with(
                "ui-journal-craftable",
                &[(
                    "only",
                    if self.state.craftable { "on" } else { "off" }.to_owned(),
                )],
            )),
            "detail" => Some(self.recipe_detail()),
            "studied_detail" => Some(self.studied_detail()),
            "heads_note" => Some(self.heads_note()),
            "places_note" => Some(self.places_note()),
            "note_text" => Some(self.note_text()),
            _ => None,
        }
    }

    fn tooltip(&self, id: &str, index: usize) -> Option<String> {
        let item = match id {
            "list" => {
                let &(recipe, _) = self.state.list.entries.get(self.state.scroll + index)?;
                self.content.recipes.get(recipe)?.result
            }
            "studied" => self.studied_at(index)?,
            "heads" => self.head_at(index)?,
            _ => self.items(id).get(index).copied().flatten()?,
        };
        Some(self.tooltip_of(item))
    }

    fn scroll(&mut self, id: &str, rows: i32) {
        match id {
            "studied" => return self.scroll_studied(rows),
            "heads" => return self.scroll_heads(rows),
            "notes" => return self.scroll_notes(rows),
            _ => {}
        }
        let max = self.state.list.entries.len().saturating_sub(VISIBLE_ROWS) as i32;
        self.state.scroll = (self.state.scroll as i32 + rows).clamp(0, max) as usize;
    }

    fn type_text(&mut self, id: &str, text: &str) {
        if id == "search" {
            edit(&mut self.state.search, text, MAX_SEARCH, |_| true);
            self.state.scroll = 0;
            self.refresh_recipes();
        }
    }

    fn activate(&mut self, id: &str, index: usize) {
        match id {
            "tabs" => match JournalSection::ALL.get(index) {
                Some(&section) => self.open(section),
                None if index == JournalSection::ALL.len() => {
                    self.effects
                        .push(Effect::Push(Menu::Advancements(Default::default())));
                }
                None => self.effects.extend(Effect::statistics()),
            },
            "craftable" => {
                self.state.craftable = !self.state.craftable;
                self.state.scroll = 0;
                self.refresh_recipes();
            }
            "list" => self.pick_recipe(index),
            "studied" => self.state.studied_selected = self.studied_at(index),
            "notes" => self.state.note_selected = self.note_at(index),
            "fill" => self.fill(false),
            "fill_all" => self.fill(true),
            "close" => self.effects.push(Effect::Pop),
            _ => {}
        }
    }
}

#[cfg(test)]
#[allow(clippy::unwrap_used)]
mod tests;
