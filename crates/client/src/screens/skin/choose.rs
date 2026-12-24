//! The first tab: the looks to choose from.

use super::super::menu::{Effect, UiAction};
use super::{SkinModel, VISIBLE_ROWS};
use crate::settings::SkinChoice;
use crate::skins::SkinNote;
use crate::ui::OptionRow;

/// Longest file name shown, in characters.
const LONGEST_NAME: usize = 30;
const MADE_LOOKS: [Look; 2] = [Look::Default, Look::Made];

/// A row of the first tab.
#[derive(Debug, Clone, PartialEq)]
pub(super) enum Look {
    Default,
    Made,
    File(String),
}

impl SkinModel<'_> {
    /// The looks in the list, those of the game first.
    pub(super) fn look(&self, index: usize) -> Option<Look> {
        match index.checked_sub(MADE_LOOKS.len()) {
            Some(file) => self
                .shared
                .wardrobe
                .files
                .get(file)
                .cloned()
                .map(Look::File),
            None => MADE_LOOKS.get(index).cloned(),
        }
    }

    pub(super) fn look_count(&self) -> usize {
        MADE_LOOKS.len() + self.shared.wardrobe.files.len()
    }

    /// The rows in sight.
    pub(super) fn look_rows(&self) -> Vec<OptionRow> {
        let looks = (self.first_row()..).map_while(|index| self.look(index));
        let row = |look: Look| {
            let chosen = self.is_chosen(&look);
            let value = match chosen {
                _ if self.is_refused(&look) => "ui-skin-refused",
                true => "ui-skin-worn",
                false => "ui-skin-wear",
            };
            OptionRow {
                label: match look {
                    Look::Default => self.shared.tr("ui-skin-default"),
                    Look::Made => self.shared.tr("ui-skin-made"),
                    Look::File(name) => shortened(&name),
                },
                value: self.shared.tr(value),
                highlight: chosen,
                ..OptionRow::default()
            }
        };
        looks.take(VISIBLE_ROWS).map(row).collect()
    }

    pub(super) fn is_chosen(&self, look: &Look) -> bool {
        let skin = &self.shared.settings.skin;
        match look {
            Look::Default => skin.worn == SkinChoice::Default,
            Look::Made => skin.worn == SkinChoice::Made,
            Look::File(name) => skin.worn == SkinChoice::File && skin.file == *name,
        }
    }

    fn is_refused(&self, look: &Look) -> bool {
        match (look, &self.shared.wardrobe.note) {
            (Look::File(name), Some(SkinNote::Refused(refused, _))) => name == refused,
            _ => false,
        }
    }

    pub(super) fn choose(&mut self, look: Look) {
        let skin = &mut self.shared.settings.skin;
        let before = (skin.worn, skin.file.clone());
        match look {
            Look::Default => skin.worn = SkinChoice::Default,
            Look::Made => skin.worn = SkinChoice::Made,
            Look::File(name) => {
                if self
                    .shared
                    .wardrobe
                    .try_on(&name, self.shared.content)
                    .is_none()
                {
                    return;
                }
                (skin.worn, skin.file) = (SkinChoice::File, name);
            }
        }
        if before == (skin.worn, skin.file.clone()) {
            // The same file may have been painted over since.
            self.ask(UiAction::WearSkin);
        } else {
            self.shared.effects.push(Effect::SettingsChanged);
        }
    }
}

fn shortened(name: &str) -> String {
    if name.chars().count() <= LONGEST_NAME {
        return name.to_owned();
    }
    let start: String = name.chars().take(LONGEST_NAME - 3).collect();
    format!("{start}...")
}
