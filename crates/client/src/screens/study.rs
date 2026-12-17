//! The study table's side of the inventory screen: its one cell, what studying the item
//! laid would reveal (as the server computed it), and « Study ».

use super::slots::SlotsModel;
use strata_protocol::{InventoryRequest, StudyView};

impl SlotsModel<'_> {
    fn tr_with(&self, key: &str, args: &[(&str, String)]) -> String {
        (self.content.translations).text_with(self.language, key, args)
    }

    fn study_view(&self) -> Option<&StudyView> {
        self.crafting?.view.study.as_ref()
    }

    /// « Reveals: recipe of Compass, statistics of Compass », or why nothing would.
    pub(super) fn study_note(&self) -> String {
        let Some(view) = self.study_view() else {
            return self.tr("ui-study-empty");
        };
        if !view.reveals_anything() {
            return self.tr("ui-study-nothing");
        }
        let item = (self.crafting)
            .and_then(|c| c.view.grid.get(0))
            .map(|stack| self.name(stack.item))
            .unwrap_or_default();
        let mut what: Vec<String> = (view.recipes.iter())
            .filter_map(|&recipe| self.content.recipes.get(recipe))
            .map(|recipe| self.tr_with("ui-study-recipe", &[("item", self.name(recipe.result))]))
            .collect();
        what.dedup();
        if view.stats {
            what.push(self.tr_with("ui-study-stats", &[("item", item)]));
        }
        let reveals = self.tr_with("ui-study-reveals", &[("what", what.join(", "))]);
        let fate = if view.consumed {
            "ui-study-destroys"
        } else {
            "ui-study-keeps"
        };
        format!("{reveals}\n{}", self.tr(fate))
    }

    pub(super) fn study(&mut self) {
        if self.study_view().is_some_and(StudyView::reveals_anything) {
            self.inventory.request(InventoryRequest::Study);
        }
    }
}
