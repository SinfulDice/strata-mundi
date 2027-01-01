//! The journal's notes: the messages read, in that order, each beside its signer's seal
//! (or the item it came from); the selected one shown whole, with its signature.

use super::{JournalModel, NOTE_ROWS};
use crate::ui::ListRow;
use strata_core::id::Identifier;
use strata_core::messages::{signature_key, text_key};

/// Characters of a note shown under its title in the list.
const PREVIEW_CHARS: usize = 28;

impl JournalModel<'_> {
    pub(super) fn note_rows(&self) -> Vec<ListRow> {
        (self.notes.iter())
            .skip(self.state.notes_scroll)
            .take(NOTE_ROWS)
            .map(|note| {
                let icon = self.content.messages.icon(note);
                ListRow {
                    title: match icon {
                        Some(item) => self.name(item),
                        None => self.tr("ui-journal-message-own"),
                    },
                    detail: preview(&self.tr(&text_key(note))),
                    icon: None,
                    item: icon,
                    unknown: false,
                    dim: false,
                    badges: Vec::new(),
                }
            })
            .collect()
    }

    pub(super) fn note_at(&self, index: usize) -> Option<Identifier> {
        self.notes.get(self.state.notes_scroll + index).cloned()
    }

    pub(super) fn note_index(&self) -> Option<usize> {
        let selected = self.state.note_selected.as_ref()?;
        let index = self.notes.iter().position(|n| n == selected)?;
        (index.checked_sub(self.state.notes_scroll)).filter(|&i| i < NOTE_ROWS)
    }

    /// The selected note, whole and signed, or why the list is empty.
    pub(super) fn note_text(&self) -> String {
        let Some(note) = self.state.note_selected.as_ref() else {
            return match self.notes.is_empty() {
                true => self.tr("ui-journal-messages-empty"),
                false => String::new(),
            };
        };
        let text = self.tr(&text_key(note));
        let signer = (self.content.messages.get(note)).and_then(|m| m.signer.as_ref());
        match signer {
            Some(signer) => format!("{text}\n\n{}", self.tr(&signature_key(signer))),
            None => text,
        }
    }

    pub(super) fn scroll_notes(&mut self, rows: i32) {
        let max = self.notes.len().saturating_sub(NOTE_ROWS) as i32;
        let at = (self.state.notes_scroll as i32 + rows).clamp(0, max);
        self.state.notes_scroll = at as usize;
    }
}

/// The start of a note, cut on a word.
fn preview(text: &str) -> String {
    if text.chars().count() <= PREVIEW_CHARS {
        return text.to_owned();
    }
    let cut: String = text.chars().take(PREVIEW_CHARS).collect();
    let words = cut.rsplit_once(' ').map_or(cut.as_str(), |(head, _)| head);
    format!("{words}…")
}
