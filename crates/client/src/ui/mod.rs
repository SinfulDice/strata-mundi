//! Home-made pixel-art interface: screens described in RON (`assets/ui/`), drawn as quads
//! from one atlas, navigable with mouse, keyboard and gamepad.

mod atlas;
mod def;
mod focus;
mod model;
mod painter;
mod pointer;
mod rect;
mod repeat;
pub mod rich;
mod theme;
mod widgets;

pub use atlas::{ICON_SIZE, PORTRAIT_SIZE, UiAtlas, item_icon};
pub use def::{Node, ScreenDef};
pub use focus::{Direction, navigate};
pub use model::{
    Badge, HeadingMark, Hit, HitKind, ListRow, LogLine, MarkLook, NodeState, OptionRow, PartyRow,
    ScreenModel, SlotMark, SlotPress, Tone, TreeNode, TreeView,
};
pub use painter::{Painter, UiVertex, auto_scale};
pub use pointer::{RowPart, SLIDER_KNOB, row_part, row_zones, track_fraction, wheel_adjusts};
pub use rect::Rect;
pub use repeat::HoldRepeat;
pub use theme::Theme;
pub use widgets::{UiContext, draw_screen};

use crate::settings::FontChoice;
use std::path::{Path, PathBuf};
use strata_core::crafting::Benches;

/// Group id of a bench's arrangement in the inventory screen: `bench_layout_<layout>`.
pub const BENCH_LAYOUT_PREFIX: &str = "bench_layout_";
use strata_core::font::FontSource;
use strata_core::pack::{PackError, PackSet, read_ron};

/// Every screen layout, one file each in `assets/ui/`.
#[derive(Clone)]
pub struct ScreenDefs {
    pub hud: ScreenDef,
    pub inventory: ScreenDef,
    /// Survival inventory, and the same with an open container.
    pub slots: ScreenDef,
    pub title: ScreenDef,
    pub worlds: ScreenDef,
    pub create_world: ScreenDef,
    pub world_generation: ScreenDef,
    pub world_options: ScreenDef,
    pub confirm_delete: ScreenDef,
    pub pause: ScreenDef,
    pub options: ScreenDef,
    pub hud_editor: ScreenDef,
    pub keyboard: ScreenDef,
    pub notice: ScreenDef,
    pub crash: ScreenDef,
    pub console: ScreenDef,
    pub journal: ScreenDef,
    pub death: ScreenDef,
    pub statistics: ScreenDef,
    pub book: ScreenDef,
    pub sign: ScreenDef,
    pub advancements: ScreenDef,
    pub skin: ScreenDef,
    pub orders: ScreenDef,
}

impl ScreenDefs {
    fn all(&self) -> [&ScreenDef; 24] {
        [
            &self.hud,
            &self.inventory,
            &self.slots,
            &self.title,
            &self.worlds,
            &self.create_world,
            &self.world_generation,
            &self.world_options,
            &self.confirm_delete,
            &self.pause,
            &self.options,
            &self.hud_editor,
            &self.keyboard,
            &self.notice,
            &self.crash,
            &self.console,
            &self.journal,
            &self.death,
            &self.statistics,
            &self.book,
            &self.sign,
            &self.advancements,
            &self.skin,
            &self.orders,
        ]
    }
}

/// Interface files: theme, screen layouts and the fonts.
#[derive(Clone)]
pub struct UiAssets {
    pub theme: Theme,
    pub screens: ScreenDefs,
    pub font: FontSource,
    /// Accessibility option; the pixel font stays in use if it is missing or broken.
    pub readable_font: Option<FontSource>,
}

impl UiAssets {
    /// The font for `choice`, falling back to the pixel font.
    pub fn font_for(&self, choice: FontChoice) -> &FontSource {
        match (choice, &self.readable_font) {
            (FontChoice::Readable, Some(font)) => font,
            _ => &self.font,
        }
    }

    /// `None` (with the errors) if a required file is missing or broken.
    pub fn load(ui_dir: &Path, packs: &PackSet, errors: &mut Vec<PackError>) -> Option<Self> {
        let mut read =
            |name: &str| read_or_report::<ScreenDef>(&ui_dir.join(format!("{name}.ron")), errors);
        let screens = ScreenDefs {
            hud: read("hud")?,
            inventory: read("creative_inventory")?,
            slots: read("inventory")?,
            title: read("title")?,
            worlds: read("worlds")?,
            create_world: read("create_world")?,
            world_generation: read("world_generation")?,
            world_options: read("world_options")?,
            confirm_delete: read("confirm_delete")?,
            pause: read("pause")?,
            options: read("options")?,
            hud_editor: read("hud_editor")?,
            keyboard: read("keyboard")?,
            notice: read("notice")?,
            crash: read("crash")?,
            console: read("console")?,
            journal: read("journal")?,
            death: read("death")?,
            statistics: read("statistics")?,
            book: read("book")?,
            sign: read("sign")?,
            advancements: read("advancements")?,
            skin: read("skin")?,
            orders: read("orders")?,
        };
        let theme = read_or_report(&ui_dir.join("theme.ron"), errors);
        let font = FontSource::load(packs, "pixel", errors);
        let mut optional_errors = Vec::new();
        let readable_font = FontSource::load(packs, "readable", &mut optional_errors);
        for error in optional_errors {
            tracing::warn!(%error, "readable font unavailable");
        }
        Some(Self {
            theme: theme?,
            screens,
            font: font?,
            readable_font,
        })
    }

    /// A bench whose layout has no group `bench_layout_<layout>` in the inventory screen
    /// gets the plain one, and a pack error.
    pub fn check_bench_layouts(&self, benches: &mut Benches, errors: &mut Vec<PackError>) {
        let screen = &self.screens.slots;
        let exists = |layout: &str| screen.has_group(&format!("{BENCH_LAYOUT_PREFIX}{layout}"));
        for (bench, layout) in benches.drop_layouts(exists) {
            let path = PathBuf::from(format!("benches/{}.ron", bench.name()));
            let message = format!(
                "bench `{bench}`: the inventory screen has no layout `{layout}`, the plain one is used"
            );
            errors.push(PackError::invalid(&path, message));
        }
    }

    pub fn translation_keys(&self) -> Vec<String> {
        self.screens
            .all()
            .iter()
            .flat_map(|screen| screen.translation_keys())
            .collect()
    }
}

fn read_or_report<T: serde::de::DeserializeOwned>(
    path: &Path,
    errors: &mut Vec<PackError>,
) -> Option<T> {
    read_ron(path).map_err(|e| errors.push(e)).ok()
}
