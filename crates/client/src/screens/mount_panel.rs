//! What a mount or a companion wears, beside its load: what each place takes, and what the
//! player found out about it.

use super::slots::SlotsModel;
use strata_core::content::EntityTypeId;

impl SlotsModel<'_> {
    pub(super) fn species(&self, kind: EntityTypeId) -> String {
        let id = self.content.entities.identifier(kind);
        id.map_or_else(String::new, |id| self.tr(&id.translation_key("entity")))
    }

    pub(super) fn mount_text(&self, id: &str) -> Option<String> {
        let sheet = self.container.and_then(|open| open.mount.as_ref());
        if id == "upgrades_label" {
            let key = match sheet {
                Some(sheet) if sheet.companion.is_some() => "ui-companion-gear",
                Some(_) => "ui-mount-harness",
                None => "ui-storage-upgrades",
            };
            return Some(self.tr(key));
        }
        let sheet = sheet?;
        let tr = &self.content.translations;
        let number =
            |value: f32| tr.short_decimal(self.language, f64::from((value * 10.0).round() / 10.0));
        let line = |key: &str, value: Option<f32>| {
            let value = value.map_or_else(|| self.tr("ui-mount-unknown"), number);
            let args = [("value", value)];
            tr.text_with(self.language, key, &args)
        };
        let lines =
            match &sheet.companion {
                Some(companion) => {
                    let protection = companion.protection.map(f32::from);
                    let mut lines = vec![
                        line("ui-mount-health", sheet.health),
                        line("ui-companion-protection", protection),
                        line("ui-mount-speed", sheet.speed),
                    ];
                    lines.extend((companion.deeds.iter()).map(|(deed, value)| {
                        line(&format!("ui-companion-{}", deed.name()), *value)
                    }));
                    lines
                }
                None => vec![
                    line("ui-mount-speed", sheet.speed),
                    line("ui-mount-jump", sheet.jump),
                    line("ui-mount-health", sheet.health),
                ],
            };
        Some(lines.join("\n"))
    }

    /// What goes in an empty place of its harness.
    pub(super) fn place_tip(&self, place: usize) -> Option<String> {
        let open = self.container?;
        let kind = open.mount.as_ref()?.kind;
        let slot = usize::from(open.upgrades_at) + place;
        if open.contents.get(slot).is_some() {
            return None;
        }
        let place = self.content.places_of(kind).get(place)?;
        Some(self.tr(&place.translation_key("harness-place")))
    }
}
