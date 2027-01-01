//! The journal's collection of heads: one row per species the packs have, the heads found
//! first, the others a mere question mark.

use super::{HEAD_ROWS, JournalModel};
use crate::ui::ListRow;
use strata_core::content::ItemId;

impl JournalModel<'_> {
    /// The heads found by name, then `None` for each one missing.
    fn collection(&self) -> Vec<Option<ItemId>> {
        let heads = &self.content.heads;
        let found = heads
            .iter()
            .filter(|head| self.knowledge.all || self.heads.contains(&head.name));
        let mut named: Vec<(String, ItemId)> = found
            .map(|head| (self.name(head.item), head.item))
            .collect();
        named.sort();
        let mut rows: Vec<_> = named.into_iter().map(|(_, item)| Some(item)).collect();
        rows.resize(heads.len(), None);
        rows
    }

    pub(super) fn head_rows(&self) -> Vec<ListRow> {
        (self.collection().into_iter())
            .skip(self.state.heads_scroll)
            .take(HEAD_ROWS)
            .map(|item| ListRow {
                title: match item {
                    Some(item) => self.name(item),
                    None => self.tr("ui-journal-head-missing"),
                },
                detail: match item {
                    Some(_) => self.tr("ui-journal-head-found"),
                    None => String::new(),
                },
                icon: None,
                item,
                unknown: item.is_none(),
                dim: item.is_none(),
                badges: Vec::new(),
            })
            .collect()
    }

    pub(super) fn head_at(&self, index: usize) -> Option<ItemId> {
        (self
            .collection()
            .get(self.state.heads_scroll + index)
            .copied())
        .flatten()
    }

    /// How many are found and how to find others.
    pub(super) fn heads_note(&self) -> String {
        let found = self.collection().iter().flatten().count();
        let args = [
            ("found", found.to_string()),
            ("all", self.content.heads.len().to_string()),
        ];
        let count = self.tr_with("ui-journal-heads-count", &args);
        match self.knowledge.all {
            true => count,
            false => format!("{count}\n\n{}", self.tr("ui-journal-heads-hint")),
        }
    }

    pub(super) fn scroll_heads(&mut self, rows: i32) {
        let max = self.content.heads.len().saturating_sub(HEAD_ROWS) as i32;
        let at = (self.state.heads_scroll as i32 + rows).clamp(0, max);
        self.state.heads_scroll = at as usize;
    }
}
