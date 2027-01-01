//! The journal's other sections: the items studied (their full tooltip once selected),
//! the places known (the landmarks and how far they are) and the bestiary, empty until
//! creatures come (v0.4).

use super::{JournalModel, STUDIED_ROWS};
use crate::ui::ListRow;
use glam::DVec3;
use strata_core::content::ItemId;
use strata_core::id::Identifier;
use strata_protocol::Landmark;

/// Under this many blocks, a place is « here ».
const HERE: f64 = 2.0;

/// A landmark of the player's dimension and its distance on the ground.
#[derive(Debug, Clone, PartialEq)]
pub struct Place {
    pub kind: Identifier,
    pub distance: f64,
}

impl Place {
    pub fn all(landmarks: &[Landmark], from: DVec3) -> Vec<Self> {
        (landmarks.iter())
            .map(|landmark| {
                let [x, _, z] = landmark.position;
                Self {
                    kind: landmark.kind.clone(),
                    distance: (x - from.x).hypot(z - from.z),
                }
            })
            .collect()
    }
}

/// The studied items by name, rebuilt when the set grows or the language changes.
#[derive(Debug, Default)]
pub(super) struct StudiedCache {
    key: Option<(usize, String)>,
    pub(super) items: Vec<ItemId>,
}

impl JournalModel<'_> {
    pub(super) fn refresh_studied(&mut self) {
        let key = (self.knowledge.studied.len(), self.language.to_owned());
        if self.state.studied.key.as_ref() == Some(&key) {
            return;
        }
        let mut named: Vec<(String, ItemId)> = (self.knowledge.studied.iter())
            .map(|&item| (self.name(item), item))
            .collect();
        named.sort();
        self.state.studied = StudiedCache {
            key: Some(key),
            items: named.into_iter().map(|(_, item)| item).collect(),
        };
    }

    pub(super) fn studied_rows(&self) -> Vec<ListRow> {
        (self.state.studied.items.iter())
            .skip(self.state.studied_scroll)
            .take(STUDIED_ROWS)
            .map(|&item| ListRow {
                title: self.name(item),
                detail: self.tr("ui-journal-studied-detail"),
                icon: None,
                item: Some(item),
                unknown: false,
                dim: false,
                badges: Vec::new(),
            })
            .collect()
    }

    pub(super) fn studied_at(&self, index: usize) -> Option<ItemId> {
        let at = self.state.studied_scroll + index;
        self.state.studied.items.get(at).copied()
    }

    /// The selected item's whole tooltip, or why the list is empty.
    pub(super) fn studied_detail(&self) -> String {
        match self.state.studied_selected {
            Some(item) => self.tooltip_of(item),
            None if self.knowledge.all => self.tr("ui-journal-studied-all"),
            None if self.state.studied.items.is_empty() => self.tr("ui-journal-studied-empty"),
            None => String::new(),
        }
    }

    pub(super) fn place_rows(&self) -> Vec<ListRow> {
        (self.places.iter())
            .map(|place| ListRow {
                title: self.tr(&place.kind.translation_key("landmark")),
                detail: if place.distance < HERE {
                    self.tr("ui-journal-place-here")
                } else {
                    let blocks = format!("{:.0}", place.distance);
                    self.tr_with("ui-journal-place-distance", &[("distance", blocks)])
                },
                icon: None,
                item: None,
                unknown: false,
                dim: false,
                badges: Vec::new(),
            })
            .collect()
    }

    pub(super) fn places_note(&self) -> String {
        match self.places.is_empty() {
            true => self.tr("ui-journal-places-empty"),
            false => String::new(),
        }
    }

    pub(super) fn scroll_studied(&mut self, rows: i32) {
        let max = self.state.studied.items.len().saturating_sub(STUDIED_ROWS) as i32;
        let at = (self.state.studied_scroll as i32 + rows).clamp(0, max);
        self.state.studied_scroll = at as usize;
    }
}
