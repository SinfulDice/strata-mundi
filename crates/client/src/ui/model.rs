use super::Rect;
use strata_core::banner::LayerPlaces;
use strata_core::content::ItemId;
use strata_core::texture::Rgba;

/// What a screen shows and how it reacts. The layout comes from the screen's RON file;
/// the model answers by widget id. Every method has a neutral default, so a model only
/// writes what its screen uses.
pub trait ScreenModel {
    /// Text bound with `@name` (labels, buttons), or the content of a text field.
    fn text(&self, _id: &str) -> Option<String> {
        None
    }
    /// Items of a grid (current page) or a row of slots.
    fn items(&self, _id: &str) -> Vec<Option<ItemId>> {
        Vec::new()
    }
    /// Counts, wear and locks of the slots of a grid, in the order of `items`.
    fn marks(&self, _id: &str) -> Vec<SlotMark> {
        Vec::new()
    }
    /// The stack carried under the pointer (inventory screens).
    fn carried(&self) -> Option<(ItemId, SlotMark)> {
        None
    }
    /// Selected tab, slot or list row.
    fn selected(&self, _id: &str) -> Option<usize> {
        None
    }
    /// Translated tab titles.
    fn tabs(&self, _id: &str) -> Vec<String> {
        Vec::new()
    }
    /// Visible rows of a list (already scrolled).
    fn rows(&self, _id: &str) -> Vec<ListRow> {
        Vec::new()
    }
    /// Rows of an options list (already scrolled).
    fn option_rows(&self, _id: &str) -> Vec<OptionRow> {
        Vec::new()
    }
    /// Slider position (0 to 1) and caption.
    fn slider(&self, _id: &str) -> Option<(f32, String)> {
        None
    }
    /// Lines of a log, oldest first.
    fn log_lines(&self, _id: &str) -> Vec<LogLine> {
        Vec::new()
    }
    /// The companions of a `Party`.
    fn party(&self, _id: &str) -> Vec<PartyRow> {
        Vec::new()
    }
    /// How full a gauge is, 0 to 1.
    fn gauge(&self, _id: &str) -> Option<f32> {
        None
    }
    /// The colour of a band.
    fn color(&self, _id: &str) -> Option<Rgba> {
        None
    }
    /// The colours to pick from.
    fn swatches(&self, _id: &str) -> Vec<Rgba> {
        Vec::new()
    }
    /// The marks of a heading strip (`None`: not drawn).
    fn heading(&self, _id: &str) -> Option<Vec<HeadingMark>> {
        None
    }
    /// The nodes and lines of a tree drawn in a window of `view` pixels (`None`: not
    /// drawn).
    fn tree(&self, _id: &str, _view: (u32, u32)) -> Option<TreeView> {
        None
    }
    /// Tooltip for an element (item names).
    fn tooltip(&self, _id: &str, _index: usize) -> Option<String> {
        None
    }
    /// Whether a `Group` is drawn.
    fn shown(&self, _id: &str) -> bool {
        true
    }
    /// An element of any kind left out (the HUD of a spectator).
    fn hidden(&self, _id: &str) -> bool {
        false
    }
    /// Where the picture of an `Image` is in the interface atlas.
    fn image(&self, _id: &str) -> Option<Rect> {
        None
    }
    /// Back (Escape, B) pressed: `true` if the model handled it (else the menu closes).
    fn back(&mut self) -> bool {
        false
    }
    /// Clicked, or confirmed with Enter / the A button.
    fn activate(&mut self, _id: &str, _index: usize) {}
    /// Left/right on a focused slider or option row, or the pointer at `fraction` of its
    /// track (click or drag; `step` is then 0).
    fn adjust(&mut self, _id: &str, _index: usize, _step: i32, _fraction: Option<f32>) {}
    /// Wheel or page keys over a list or grid.
    fn scroll(&mut self, _id: &str, _rows: i32) {}
    /// Rows a scrolled grid shows past (a grid of slots has no `rows`).
    fn scroll_position(&self, _id: &str) -> Option<usize> {
        None
    }
    /// A click or a button on an inventory slot; `false` if the element is no such slot.
    fn slot_press(&mut self, _id: &str, _index: usize, _press: SlotPress) -> bool {
        false
    }
    /// Number key `slot` pressed while pointing at an element (item → hotbar slot).
    fn quick_slot(&mut self, _id: &str, _index: usize, _slot: usize) {}
    /// Characters typed into a text field (`\u{8}` erases one).
    fn type_text(&mut self, _id: &str, _text: &str) {}
    /// The clipboard's text for an `Effect::Paste` request (`None`: no clipboard).
    fn paste(&mut self, _id: &str, _text: Option<&str>) {}
    /// Whether the text of an `Effect::Copy` reached the clipboard.
    fn copied(&mut self, _done: bool) {}
}

/// What a `Tree` widget shows: nodes on a grid of columns and rows, and their lines.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct TreeView {
    pub nodes: Vec<TreeNode>,
    /// Parent and child, by index in `nodes`.
    pub links: Vec<(usize, usize)>,
    /// Pixels from one column, and one row, to the next.
    pub step: (u32, u32),
    /// Side of a node: a slot with its item from `SLOT` up, a coloured square below.
    pub size: u32,
    /// Where column 0, row 0 lies from the widget's top-left corner (panning).
    pub offset: (i32, i32),
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct TreeNode {
    pub column: u16,
    pub row: u16,
    pub item: ItemId,
    pub state: NodeState,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum NodeState {
    Done,
    /// Its parent is made: it can be worked toward.
    Open,
    /// Its parent is not made yet.
    Locked,
}

/// One mark of a `Heading` strip.
#[derive(Debug, Clone, PartialEq)]
pub struct HeadingMark {
    /// -1 at the left edge, 1 at the right.
    pub at: f32,
    pub look: MarkLook,
}

#[derive(Debug, Clone, PartialEq)]
pub enum MarkLook {
    /// A letter of a point; `major` for the four cardinal ones (brighter).
    Label { text: String, major: bool },
    /// A short line between the points.
    Tick,
    /// A diamond of a colour of the theme's `bars` (a landmark).
    Diamond(String),
}

/// How the pointer or a button acted on an inventory slot.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SlotPress {
    Click(strata_core::inventory::Click),
    ToggleLock,
}

/// What is drawn over an item in a slot.
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct SlotMark {
    /// Shown when above 1.
    pub count: u16,
    /// Uses left, 0 to 1, for items that wear.
    pub wear: Option<f32>,
    pub locked: bool,
    /// Left out by a search.
    pub dim: bool,
    /// Patterns of a banner, drawn over its icon.
    pub layers: LayerPlaces,
    /// The colour laid over the part of its icon that takes a dye.
    pub dye: Option<Rgba>,
}

/// One companion of a `Party` widget.
#[derive(Debug, Clone, PartialEq)]
pub struct PartyRow {
    pub text: String,
    /// 0 to 1.
    pub health: f32,
    /// Not here yet.
    pub dim: bool,
}

/// One line of a `Log` widget.
#[derive(Debug, Clone, PartialEq)]
pub struct LogLine {
    pub text: String,
    pub tone: Tone,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Tone {
    Normal,
    /// Echo of what the player typed.
    Dim,
    Error,
}

/// One line of a `List` widget.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct ListRow {
    pub title: String,
    pub detail: String,
    /// Image in the interface atlas (world capture).
    pub icon: Option<Rect>,
    /// An item drawn in a slot instead of the image (recipes).
    pub item: Option<ItemId>,
    /// A question mark in a slot: something still to find.
    pub unknown: bool,
    /// Shown greyed (a world that cannot be opened).
    pub dim: bool,
    /// Small marks after the title (a hardcore world, commands used).
    pub badges: Vec<Badge>,
}

/// A small mark drawn after a list row's title.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Badge {
    /// One life only: a red heart.
    Hardcore,
    /// Hardcore and over: a grey heart (it can only be watched).
    Locked,
    /// A cheating command was used: a golden prompt.
    Commands,
}

/// One line of an `OptionList`: a name, its current value and, for ranges, a gauge.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct OptionRow {
    pub label: String,
    pub value: String,
    /// Position of a range setting (0 to 1), drawn as a bar.
    pub gauge: Option<f32>,
    /// Left/right step through the values: drawn between ‹ › arrows that can be clicked.
    pub arrows: bool,
    /// Waiting for something (a key to bind).
    pub highlight: bool,
}

/// One interactive element on screen, for clicks and focus navigation.
#[derive(Debug, Clone, PartialEq)]
pub struct Hit {
    pub id: String,
    pub index: usize,
    pub rect: super::Rect,
    pub kind: HitKind,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum HitKind {
    Button,
    TextField,
    Slider,
    /// A row of an options list: left/right change it, confirm toggles or opens it.
    Option,
    Slot,
    /// Not interactive in play; selectable in the HUD editor.
    Element,
}
