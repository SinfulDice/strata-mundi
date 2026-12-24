//! The skin screen: which look to wear, and the simple editor. The portrait beside both
//! turns by itself until it is turned by hand.

mod editor;

use super::Screens;
use super::menu::{Effect, Menu, Shared, UiAction};
use crate::settings::{Settings, SkinChoice};
use crate::skins::{SkinNote, Wardrobe};
use crate::ui::{OptionRow, Rect, ScreenModel, UiAtlas};
use std::sync::Arc;
use strata_core::content::Content;
use strata_core::texture::{Rgba, RgbaImage};

/// Rows visible at once (matches `skin.ron`).
const VISIBLE_ROWS: usize = 7;
const VISIBLE_PARTS: usize = 3;
/// Pixels of the portrait (matches `skin.ron`).
pub const LOOK_SIZE: (u32, u32) = (80, 140);
/// Longest file name shown, in characters.
const LONGEST_NAME: usize = 30;
/// Degrees per second, and from one picture to the next.
const TURN_SPEED: f32 = 40.0;
const TURN_STEP: f32 = 6.0;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum SkinTab {
    #[default]
    Choose,
    Editor,
}

impl SkinTab {
    const ALL: [(Self, &'static str); 2] = [
        (Self::Choose, "ui-skin-tab-choose"),
        (Self::Editor, "ui-skin-tab-editor"),
    ];
}

#[derive(Debug, Default)]
pub struct SkinState {
    pub tab: SkinTab,
    scroll: usize,
    /// Which colour the editor changes, among those in sight.
    area: usize,
    /// The sliders, for the colour they made: a grey forgets its hue.
    tuned: Option<(Rgba, [f32; 3])>,
    turn: f32,
    spins: bool,
    /// The portrait wears what the player does, in a world.
    pub dressed: bool,
}

impl SkinState {
    pub fn new(tab: SkinTab, settings: &Settings) -> Self {
        Self {
            tab,
            turn: 25.0,
            dressed: true,
            spins: !settings.interface.reduce_camera_effects,
            ..Self::default()
        }
    }

    pub fn advance(&mut self, seconds: f32) {
        if self.spins {
            self.turn = (self.turn + TURN_SPEED * seconds).rem_euclid(360.0);
        }
    }

    pub fn yaw(&self) -> f32 {
        (self.turn / TURN_STEP).floor() * TURN_STEP
    }

    /// What the portrait wears.
    pub fn look(
        &self,
        wardrobe: &mut Wardrobe,
        settings: &Settings,
        content: &Content,
    ) -> Option<Arc<RgbaImage>> {
        match self.tab {
            SkinTab::Choose => wardrobe.worn().cloned(),
            SkinTab::Editor => wardrobe.made(&settings.skin.design, content),
        }
    }
}

impl Effect {
    /// Opens the skin screen, on the pictures now in the folder.
    pub fn skins(settings: &Settings) -> [Self; 2] {
        let state = SkinState::new(SkinTab::Choose, settings);
        [
            Self::Push(Menu::Skin(state)),
            Self::Action(UiAction::RefreshSkins),
        ]
    }
}

impl Screens {
    /// Writes the template and its guide, named in the language of the interface.
    pub fn export_skin_template(&mut self, content: &Content) {
        let language = &self.settings.interface.language;
        let name = |key: &str| content.translations.text(language, key);
        let font = self.assets.font.font(1);
        self.wardrobe.export_template(content, &font, &name);
    }

    /// For captures: the skin screen alone, on the look the settings name.
    pub fn show_skins(&mut self, tab: SkinTab, content: &Content) {
        self.wardrobe.refresh();
        self.wardrobe.put_on(&self.settings.skin, content);
        self.in_world = true;
        self.stack = vec![Menu::Skin(SkinState::new(tab, &self.settings))];
    }
}

pub struct SkinModel<'a> {
    pub state: &'a mut SkinState,
    pub shared: Shared<'a>,
}

/// A row of the first tab.
#[derive(Debug, Clone, PartialEq)]
enum Look {
    Default,
    Made,
    File(String),
}

impl SkinModel<'_> {
    fn looks(&self) -> Vec<Look> {
        let files = self.shared.wardrobe.files.iter().cloned().map(Look::File);
        [Look::Default, Look::Made]
            .into_iter()
            .chain(files)
            .collect()
    }

    fn is_chosen(&self, look: &Look) -> bool {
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

    fn choose(&mut self, look: Look) {
        let skin = &mut self.shared.settings.skin;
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
        // The same file may have been painted over since.
        self.ask(UiAction::RefreshSkins);
        self.shared.effects.push(Effect::SettingsChanged);
    }

    fn ask(&mut self, action: UiAction) {
        self.shared.effects.push(Effect::Action(action));
    }

    fn row_count(&self) -> (usize, usize) {
        match self.state.tab {
            SkinTab::Choose => (self.looks().len(), VISIBLE_ROWS),
            SkinTab::Editor => (self.kinds().len(), VISIBLE_PARTS),
        }
    }

    /// What went well or wrong, or else what the screen is for.
    fn message(&self, bad: bool) -> Option<String> {
        if let Some(note) = &self.shared.wardrobe.note {
            let (key, args) = note.message();
            return (note.is_bad() == bad).then(|| self.shared.tr_with(key, &args));
        }
        let editor = self.state.tab == SkinTab::Editor;
        let key = match editor {
            _ if bad => return None,
            true if self.is_chosen(&Look::Made) => "ui-skin-editor-help",
            true => "ui-skin-editor-not-worn",
            false => "ui-skin-choose-help",
        };
        Some(self.shared.tr(key))
    }
}

impl ScreenModel for SkinModel<'_> {
    fn tabs(&self, _: &str) -> Vec<String> {
        SkinTab::ALL.map(|(_, key)| self.shared.tr(key)).to_vec()
    }

    fn selected(&self, id: &str) -> Option<usize> {
        match id {
            "tabs" => SkinTab::ALL
                .iter()
                .position(|(tab, _)| *tab == self.state.tab),
            "swatches" => self.swatch(),
            _ => None,
        }
    }

    fn shown(&self, id: &str) -> bool {
        match id {
            "dressing" => self.shared.inventory.is_some(),
            _ => (id == "editor") == (self.state.tab == SkinTab::Editor),
        }
    }

    fn image(&self, id: &str) -> Option<Rect> {
        let slot = UiAtlas::portrait_slot();
        (id == "look").then_some(Rect {
            w: LOOK_SIZE.0,
            h: LOOK_SIZE.1,
            ..slot
        })
    }

    fn text(&self, id: &str) -> Option<String> {
        match id {
            "folder" => Some(self.shared.wardrobe.folder().display().to_string()),
            "message" => self.message(false),
            "problem" => self.message(true),
            "dressed" => Some(self.shared.tr(match self.state.dressed {
                true => "ui-skin-dressed",
                false => "ui-skin-undressed",
            })),
            "spin" => Some(if self.state.spins { "||" } else { ">" }.to_owned()),
            _ => None,
        }
    }

    fn option_rows(&self, id: &str) -> Vec<OptionRow> {
        match id {
            "skins" => (self
                .looks()
                .iter()
                .skip(self.state.scroll)
                .take(VISIBLE_ROWS))
            .map(|look| {
                let chosen = self.is_chosen(look);
                let value = match chosen {
                    _ if self.is_refused(look) => "ui-skin-refused",
                    true => "ui-skin-worn",
                    false => "ui-skin-wear",
                };
                OptionRow {
                    label: match look {
                        Look::Default => self.shared.tr("ui-skin-default"),
                        Look::Made => self.shared.tr("ui-skin-made"),
                        Look::File(name) => shortened(name),
                    },
                    value: self.shared.tr(value),
                    highlight: chosen,
                    ..OptionRow::default()
                }
            })
            .collect(),
            "parts" => self.part_rows(),
            "area" => self.area_row().into_iter().collect(),
            _ => Vec::new(),
        }
    }

    fn swatches(&self, _: &str) -> Vec<Rgba> {
        self.area()
            .map_or_else(Vec::new, |area| area.swatches.clone())
    }

    fn slider(&self, id: &str) -> Option<(f32, String)> {
        match id {
            "turn" => Some((self.state.yaw() / 360.0, self.shared.tr("ui-skin-turn"))),
            _ => self.tone(id),
        }
    }

    fn scroll(&mut self, _: &str, rows: i32) {
        let (count, visible) = self.row_count();
        let max = count.saturating_sub(visible) as i32;
        self.state.scroll = (self.state.scroll as i32 + rows).clamp(0, max) as usize;
    }

    fn scroll_position(&self, _: &str) -> Option<usize> {
        Some(self.state.scroll)
    }

    fn adjust(&mut self, id: &str, index: usize, step: i32, fraction: Option<f32>) {
        match id {
            "turn" => {
                self.state.spins = false;
                self.state.turn = match fraction {
                    Some(fraction) => (fraction * 360.0).min(359.0),
                    None => (self.state.yaw() + step as f32 * 3.0 * TURN_STEP).rem_euclid(360.0),
                };
            }
            "parts" if step != 0 => self.change_part(index, step),
            "area" if step != 0 => self.change_area(step),
            _ => self.tune(id, step, fraction),
        }
    }

    fn activate(&mut self, id: &str, index: usize) {
        match id {
            "tabs" => {
                self.state.tab = SkinTab::ALL.get(index).map_or(SkinTab::Choose, |t| t.0);
                self.state.scroll = 0;
            }
            "skins" => {
                if let Some(look) = self.looks().into_iter().nth(self.state.scroll + index) {
                    self.choose(look);
                }
            }
            "open" => self.ask(UiAction::OpenSkinFolder),
            "refresh" => self.ask(UiAction::RefreshSkins),
            "template" => self.ask(UiAction::ExportSkinTemplate),
            "spin" => self.state.spins = !self.state.spins,
            "dressed" => self.state.dressed = !self.state.dressed,
            "back" => self.shared.effects.push(Effect::Pop),
            _ => self.activate_editor(id, index),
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

/// Texts chosen here rather than in `skin.ron`.
#[cfg(test)]
pub fn translation_keys(content: &Content) -> Vec<String> {
    use strata_core::content::SkinPartKind;
    use strata_core::rig::{FACE_KEYS, LAYER_KEYS};
    let maker = &content.skin_maker;
    let mut keys: Vec<String> = SkinPartKind::ALL
        .iter()
        .flat_map(|kind| {
            let parts = maker
                .parts(*kind)
                .map(|p| p.id.translation_key("skin-part"));
            parts.chain([kind.translation_key().to_owned()])
        })
        .collect();
    let areas = maker.all_areas().iter();
    keys.extend(areas.map(|area| area.id.translation_key("skin-color")));
    let bones = crate::avatar::body_rig(content)
        .into_iter()
        .flat_map(|rig| {
            (rig.cubes.iter()).map(|cube| format!("skin-zone-{}", rig.bones[cube.bone].name))
        });
    keys.extend(bones);
    let fixed = SkinTab::ALL.iter().map(|(_, key)| *key);
    let fixed = fixed.chain(FACE_KEYS).chain(LAYER_KEYS).chain(editor::KEYS);
    keys.extend(fixed.map(str::to_owned));
    keys.extend(
        [
            "ui-skin-error-unreadable",
            "ui-skin-error-heavy",
            "ui-skin-error-not-png",
            "ui-skin-error-broken",
            "ui-skin-error-size",
            "ui-skin-error-hole",
            "ui-skin-exported",
            "ui-skin-template-written",
            "ui-skin-not-written",
            "ui-skin-not-opened",
            "ui-skin-incomplete",
            "ui-skin-editor-help",
            "ui-skin-editor-not-worn",
            "ui-skin-choose-help",
            "ui-skin-dressed",
            "ui-skin-undressed",
            "ui-skin-worn",
            "ui-skin-wear",
            "ui-skin-refused",
            "ui-skin-default",
            "ui-skin-made",
            "ui-skin-turn",
        ]
        .map(str::to_owned),
    );
    keys
}

#[cfg(test)]
mod tests;
