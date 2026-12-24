//! The editor: a part of each kind, then the colour of one area at a time, from its
//! swatches or by hue, saturation and brightness.

use super::SkinModel;
use crate::screens::menu::Effect;
use crate::settings::SkinChoice;
use crate::skins::{from_hsv, to_hsv};
use crate::ui::OptionRow;
use strata_core::content::{SkinArea, SkinDesign, SkinPartKind};
use strata_core::rng::Rng;
use strata_core::texture::{HexColor, Rgba};

/// The sliders, by widget: caption, and how far one step goes.
const TONES: [(&str, &str, f32); 3] = [
    ("hue", "ui-skin-hue", 1.0 / 72.0),
    ("saturation", "ui-skin-saturation", 0.02),
    ("brightness", "ui-skin-brightness", 0.02),
];
#[cfg(test)]
pub const KEYS: [&str; 4] = [TONES[0].1, TONES[1].1, TONES[2].1, "ui-skin-color-of"];

impl SkinModel<'_> {
    fn design(&self) -> &SkinDesign {
        &self.shared.settings.skin.design
    }

    /// Worn from the first change.
    fn change(&mut self, change: impl FnOnce(&mut SkinDesign)) {
        let skin = &mut self.shared.settings.skin;
        change(&mut skin.design);
        skin.worn = SkinChoice::Made;
        self.shared.effects.push(Effect::SettingsChanged);
    }

    /// The kinds of parts that leave a choice; hair first, it is what one looks for.
    pub(super) fn kinds(&self) -> Vec<SkinPartKind> {
        let maker = &self.shared.content.skin_maker;
        let kinds = SkinPartKind::ALL.into_iter().rev();
        kinds.filter(|k| maker.parts(*k).count() > 1).collect()
    }

    pub(super) fn part_rows(&self) -> Vec<OptionRow> {
        let maker = &self.shared.content.skin_maker;
        let kinds = self.kinds().into_iter();
        kinds
            .skip(self.state.scroll)
            .take(super::VISIBLE_PARTS)
            .map(|kind| OptionRow {
                label: self.shared.tr(kind.translation_key()),
                value: (maker.part(self.design(), kind)).map_or_else(String::new, |part| {
                    self.shared.tr(&part.id.translation_key("skin-part"))
                }),
                arrows: true,
                ..OptionRow::default()
            })
            .collect()
    }

    pub(super) fn change_part(&mut self, index: usize, step: i32) {
        let Some(&kind) = self.kinds().get(self.state.scroll + index) else {
            return;
        };
        let maker = &self.shared.content.skin_maker;
        let worn = maker.part(self.design(), kind).map(|part| &part.id);
        let ids: Vec<_> = maker.parts(kind).map(|part| &part.id).collect();
        let at = ids.iter().position(|id| Some(*id) == worn).unwrap_or(0);
        if let Some(id) = ids.get(turned(at, step, ids.len())) {
            let id = (*id).clone();
            self.change(|design| {
                design.parts.insert(kind, id);
            });
        }
    }

    pub(super) fn area(&self) -> Option<&SkinArea> {
        let areas = self.shared.content.skin_maker.areas(self.design());
        // Another outfit may have fewer.
        let last = areas.len().checked_sub(1)?;
        areas.get(self.state.area.min(last)).copied()
    }

    pub(super) fn area_row(&self) -> Option<OptionRow> {
        let area = self.area()?;
        Some(OptionRow {
            label: self.shared.tr("ui-skin-color-of"),
            value: self.shared.tr(&area.id.translation_key("skin-color")),
            arrows: true,
            ..OptionRow::default()
        })
    }

    pub(super) fn change_area(&mut self, step: i32) {
        let count = self.shared.content.skin_maker.areas(self.design()).len();
        self.state.area = turned(self.state.area.min(count.max(1) - 1), step, count);
    }

    pub(super) fn swatch(&self) -> Option<usize> {
        let area = self.area()?;
        let color = area.color(self.design());
        area.swatches.iter().position(|swatch| *swatch == color)
    }

    fn color(&self) -> Option<Rgba> {
        Some(self.area()?.color(self.design()))
    }

    fn paint(&mut self, color: Rgba) {
        let Some(id) = self.area().map(|area| area.id.clone()) else {
            return;
        };
        self.change(|design| {
            design.colors.insert(id, HexColor(color));
        });
    }

    fn hsv(&self) -> Option<[f32; 3]> {
        let color = self.color()?;
        let tuned = self.state.tuned.filter(|(made, _)| *made == color);
        Some(tuned.map_or_else(|| to_hsv(color), |(_, hsv)| hsv))
    }

    pub(super) fn tone(&self, id: &str) -> Option<(f32, String)> {
        let index = TONES.iter().position(|(name, ..)| *name == id)?;
        let value = self.hsv()?[index];
        let shown = match index {
            0 => value * 360.0,
            _ => value * 100.0,
        };
        let args = [("value", format!("{shown:.0}"))];
        Some((value, self.shared.tr_with(TONES[index].1, &args)))
    }

    pub(super) fn tune(&mut self, id: &str, step: i32, fraction: Option<f32>) {
        let index = TONES.iter().position(|(name, ..)| *name == id);
        let Some((index, mut hsv)) = index.zip(self.hsv()) else {
            return;
        };
        let moved = hsv[index] + step as f32 * TONES[index].2;
        hsv[index] = fraction.unwrap_or(moved).clamp(0.0, 1.0);
        let color = from_hsv(hsv);
        self.state.tuned = Some((color, hsv));
        self.paint(color);
    }

    pub(super) fn activate_editor(&mut self, id: &str, index: usize) {
        match id {
            "parts" => self.change_part(index, 1),
            "area" => self.change_area(1),
            "swatches" => {
                let swatch = self.area().and_then(|area| area.swatches.get(index));
                if let Some(color) = swatch.copied() {
                    self.paint(color);
                }
            }
            "random" => {
                let now = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH);
                let seed = now.map_or(0, |time| time.as_nanos() as u64);
                let design = self.shared.content.skin_maker.random(&mut Rng::new(seed));
                self.change(|old| *old = design);
            }
            "reset" => self.change(|design| *design = SkinDesign::default()),
            "export" => {
                let design = &self.shared.settings.skin.design;
                (self.shared.wardrobe).export(design, self.shared.content);
            }
            _ => {}
        }
    }
}

/// `step` places on from `at`, round and round.
fn turned(at: usize, step: i32, count: usize) -> usize {
    (at as i64 + i64::from(step)).rem_euclid(count.max(1) as i64) as usize
}
