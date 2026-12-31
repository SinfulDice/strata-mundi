//! The lists of the work stations in the inventory screen: the stonecutter's variants,
//! the anvil's upgrades and the benches' recipes. Each takes clicks like slots, shows a
//! choice and tooltips. Also the stonecutter's and the furnace's notes.

use super::slots::SlotsModel;
use crate::ui::{SlotMark, SlotPress};
use strata_core::banner::MAX_BANNER_LAYERS;
use strata_core::content::ItemId;
use strata_core::crafting::{LOOM_BANNER, LOOM_COPY};
use strata_core::inventory::{Click, ItemStack};
use strata_protocol::InventoryRequest;

/// The stonecutter shows this many results a row, and this many rows.
const CUT_COLUMNS: usize = 4;
const CUT_ROWS: usize = 3;

impl SlotsModel<'_> {
    pub(super) fn list_items(&self, id: &str) -> Option<Vec<Option<ItemId>>> {
        match id {
            "cut_choices" => Some(self.shown_cuts().map(|(_, s)| Some(s.item)).collect()),
            "anvil_choices" => Some(self.anvil_icons()),
            "bench_choices" => Some(self.bench_icons()),
            "chest_filter" => Some(self.filter_cells()),
            _ => None,
        }
    }

    pub(super) fn list_selected(&self, id: &str) -> Option<usize> {
        match id {
            "cut_choices" => {
                let chosen = self.crafting?.view.chosen?;
                self.shown_cuts().position(|(index, _)| *index == chosen)
            }
            "anvil_choices" => self.anvil_selected(),
            "bench_choices" => self.bench_selected(),
            _ => None,
        }
    }

    /// `Some` for a list (its tooltip, if any), `None` for anything else.
    pub(super) fn list_tooltip(&self, id: &str, index: usize) -> Option<Option<String>> {
        match id {
            "cut_choices" => {
                let shown = self.shown_cuts().nth(index);
                Some(shown.map(|(_, stack)| self.cut_tip(stack)))
            }
            "anvil_choices" => Some(self.anvil_tooltip(index)),
            "bench_choices" => Some(self.bench_tooltip(index)),
            "chest_filter" => Some(self.filter_cell_tip(index)),
            "filter_mode" => Some(Some(self.filter_mode_tip())),
            "anvil" => self.anvil_cell_tip(index).map(Some),
            "accessories" => self.accessory_slot_tip(index).map(Some),
            "looks" => self.look_slot_tip(index).map(Some),
            "chest_upgrades" | "gear" => self.place_tip(index).map(Some),
            "back" => self.back_slot_tip().map(Some),
            _ => None,
        }
    }

    pub(super) fn list_press(&mut self, id: &str, index: usize, press: SlotPress) -> Option<bool> {
        match id {
            "cut_choices" => Some(self.choose_cut(index, press)),
            "anvil_choices" => Some(self.choose_upgrade(index, press)),
            "bench_choices" => Some(self.choose_bench_recipe(index, press)),
            "chest_filter" => Some(self.set_filter_cell(index, press)),
            _ => None,
        }
    }

    /// What the stonecutter can make of the item laid: (recipe index, result).
    fn cuts(&self) -> impl Iterator<Item = &(u16, ItemStack)> {
        self.crafting.into_iter().flat_map(|c| c.view.cuts.iter())
    }

    /// A variant of the stonecutter, or the pattern a banner would get.
    fn cut_tip(&self, stack: &ItemStack) -> String {
        let mut layers = self.content.banner_stack_lines(stack, self.language);
        layers.pop().unwrap_or_else(|| self.item_tip(stack.item))
    }

    /// The patterns drawn on the banners offered by the loom.
    pub(super) fn cut_marks(&self) -> Vec<SlotMark> {
        (self.shown_cuts())
            .map(|(_, stack)| SlotMark {
                layers: self.content.stack_layers(stack),
                ..SlotMark::default()
            })
            .collect()
    }

    pub(super) fn loom_note(&self) -> String {
        let cell = |index: usize| self.crafting.and_then(|c| c.view.grid.get(index));
        if cell(LOOM_BANNER).is_some_and(|stack| self.content.banners.is_gear(stack.item)) {
            return self.tr("ui-loom-dye");
        }
        let full = cell(LOOM_BANNER)
            .is_some_and(|stack| self.content.banners.of_stack(stack).0.len() >= MAX_BANNER_LAYERS);
        let copies = self.crafting.is_some_and(|c| c.view.result.is_some());
        self.tr(match (cell(LOOM_COPY), full) {
            (Some(_), _) if copies => "ui-loom-copy",
            (None, true) => "ui-loom-full",
            _ => "ui-loom-help",
        })
    }

    /// The rows of `cuts` on show.
    fn shown_cuts(&self) -> impl Iterator<Item = &(u16, ItemStack)> {
        let first = self.state.cut_scroll.min(self.cut_most_rows()) * CUT_COLUMNS;
        self.cuts().skip(first).take(CUT_COLUMNS * CUT_ROWS)
    }

    pub(super) fn cut_most_rows(&self) -> usize {
        let rows = self.cuts().count().div_ceil(CUT_COLUMNS);
        rows.saturating_sub(CUT_ROWS)
    }

    pub(super) fn scroll_cuts(&mut self, rows: i32) {
        let most = self.cut_most_rows();
        let now = self.state.cut_scroll.min(most);
        self.state.cut_scroll = now.saturating_add_signed(rows as isize).min(most);
    }

    fn choose_cut(&mut self, index: usize, press: SlotPress) -> bool {
        let Some(&(choice, _)) = self.shown_cuts().nth(index) else {
            return false;
        };
        if matches!(press, SlotPress::Click(Click::Primary | Click::Transfer)) {
            self.inventory.request(InventoryRequest::ChooseCut(choice));
        }
        true
    }

    pub(super) fn cutter_note(&self) -> String {
        let laid = self.crafting.is_some_and(|c| c.view.grid.get(0).is_some());
        let key = if laid && self.cuts().next().is_none() {
            "ui-stonecutter-none"
        } else {
            "ui-stonecutter-help"
        };
        self.content.translations.text(self.language, key)
    }

    /// The open furnace's speed and economy, for a usual cooking and the reference fuel.
    pub(super) fn furnace_info(&self) -> String {
        let Some(view) = self.container.and_then(|c| c.furnace) else {
            return String::new();
        };
        let Some(per_coal) = view.per_coal else {
            return String::new();
        };
        let tr = &self.content.translations;
        let number = |value: f32| tr.short_decimal(self.language, f64::from(value));
        tr.text_with(
            self.language,
            "ui-furnace-info",
            &[("time", number(view.seconds)), ("cooks", number(per_coal))],
        )
    }
}

#[cfg(test)]
#[path = "station_lists_tests.rs"]
mod tests;
