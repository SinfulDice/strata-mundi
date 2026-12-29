//! Screen descriptions read from `assets/ui/*.ron`: what is where. Behaviour lives in Rust
//! screen models. Internal format until v1.1, when mods will be able to change it.

use serde::Deserialize;

#[derive(Debug, Clone, Deserialize)]
#[serde(rename = "Screen")]
pub struct ScreenDef {
    pub root: Vec<Node>,
}

/// Where a node attaches to its parent; `at` is an offset from that point.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
pub enum Anchor {
    TopLeft,
    Top,
    TopRight,
    Left,
    Center,
    Right,
    BottomLeft,
    Bottom,
    BottomRight,
}

#[derive(Debug, Clone, Deserialize)]
pub enum Node {
    /// Darkens everything behind a menu.
    Shade,
    Panel {
        id: String,
        anchor: Anchor,
        at: (i32, i32),
        size: (u32, u32),
        children: Vec<Node>,
    },
    /// Children drawn only while the model shows the group (a tab's content).
    Group { id: String, children: Vec<Node> },
    /// A picture made by the model (a map), stretched to `size`.
    Image {
        id: String,
        anchor: Anchor,
        at: (i32, i32),
        size: (u32, u32),
    },
    /// `text` is a translation key (it may hold markup, see `ui::rich`), or `@name` for
    /// text supplied by the screen model.
    Label {
        id: String,
        anchor: Anchor,
        at: (i32, i32),
        text: String,
        #[serde(default)]
        boxed: bool,
        #[serde(default)]
        dim: bool,
        /// Whole-number magnification (titles, the logo).
        #[serde(default = "one")]
        size: u32,
        /// Width beyond which the text goes on to the next line (none: one line).
        #[serde(default)]
        wrap: Option<u32>,
        /// The point of the label put on the anchor point (the same as `anchor` if none):
        /// `Right` keeps its right edge in place whatever the text's length.
        #[serde(default)]
        origin: Option<Anchor>,
        /// Text colour, by name among the theme's HUD colours (`bars`).
        #[serde(default)]
        color: Option<String>,
    },
    /// `text` as for labels; `@name` gives buttons whose caption changes (on/off, modes).
    Button {
        id: String,
        anchor: Anchor,
        at: (i32, i32),
        size: (u32, u32),
        text: String,
    },
    /// A value moved with left/right or by dragging; the model gives position and caption.
    Slider {
        id: String,
        anchor: Anchor,
        at: (i32, i32),
        size: (u32, u32),
    },
    /// Scrolling list of rows (title, detail, optional icon), e.g. the saved worlds.
    List {
        id: String,
        anchor: Anchor,
        at: (i32, i32),
        size: (u32, u32),
        row_height: u32,
    },
    /// Settings, one per row: name on the left, value on the right.
    OptionList {
        id: String,
        anchor: Anchor,
        at: (i32, i32),
        size: (u32, u32),
        row_height: u32,
    },
    /// On-screen keyboard: one string per row, one key per character (gamepad typing).
    KeyGrid {
        id: String,
        anchor: Anchor,
        at: (i32, i32),
        rows: Vec<String>,
        key: u32,
    },
    TextField {
        id: String,
        anchor: Anchor,
        at: (i32, i32),
        size: (u32, u32),
        placeholder: String,
    },
    Tabs {
        id: String,
        anchor: Anchor,
        at: (i32, i32),
        size: (u32, u32),
    },
    ItemGrid {
        id: String,
        anchor: Anchor,
        at: (i32, i32),
        columns: u32,
        rows: u32,
    },
    /// The first item of a grid, seen larger; not clickable.
    ItemView {
        id: String,
        anchor: Anchor,
        at: (i32, i32),
        size: u32,
    },
    /// Inventory slots, every one clickable, with counts, wear and locks.
    SlotGrid {
        id: String,
        anchor: Anchor,
        at: (i32, i32),
        columns: u32,
        rows: u32,
    },
    /// A row of item slots (the hotbar).
    Slots {
        id: String,
        anchor: Anchor,
        at: (i32, i32),
        count: u32,
    },
    Crosshair {
        id: String,
        anchor: Anchor,
        at: (i32, i32),
    },
    /// A bar the model fills from 0 to 1 (a furnace's flame and arrow); a vertical one
    /// fills from the bottom.
    Gauge {
        id: String,
        anchor: Anchor,
        at: (i32, i32),
        size: (u32, u32),
        #[serde(default)]
        vertical: bool,
        /// Not drawn when the model gives no value (a bar of the HUD turned off).
        #[serde(default)]
        optional: bool,
        /// A scale rather than a bar: coloured stretches (where each ends, 0 to 1, and its
        /// colour in the theme's `bars`) under a marker at the value (temperature).
        #[serde(default)]
        segments: Vec<(f32, String)>,
    },
    /// Colours side by side, each clickable; `size` is that of one.
    Swatches {
        id: String,
        anchor: Anchor,
        at: (i32, i32),
        size: (u32, u32),
        columns: u32,
    },
    /// A bevelled strip of the model's colour (a station's title band and work surface),
    /// else of `color` (by name among the theme's `bars`), else the light panel colour.
    Band {
        id: String,
        anchor: Anchor,
        at: (i32, i32),
        size: (u32, u32),
        #[serde(default)]
        color: Option<String>,
    },
    /// The companions that go along, each over a gauge of their health; `size` is the
    /// widest gauge and the room for all of them.
    Party {
        id: String,
        anchor: Anchor,
        at: (i32, i32),
        size: (u32, u32),
    },
    /// Lines of text, newest at the bottom (the console).
    Log {
        id: String,
        anchor: Anchor,
        at: (i32, i32),
        size: (u32, u32),
    },
    /// A heading strip: the model's marks (points, ticks, landmarks) across its width.
    Heading {
        id: String,
        anchor: Anchor,
        at: (i32, i32),
        size: (u32, u32),
    },
    /// A tree of item nodes joined by lines, panned inside its rectangle (progress).
    Tree {
        id: String,
        anchor: Anchor,
        at: (i32, i32),
        size: (u32, u32),
    },
}

fn one() -> u32 {
    1
}

impl Node {
    pub fn at(&self) -> Option<(i32, i32)> {
        match self {
            Self::Shade | Self::Group { .. } => None,
            Self::Panel { at, .. }
            | Self::Image { at, .. }
            | Self::Label { at, .. }
            | Self::Button { at, .. }
            | Self::Slider { at, .. }
            | Self::List { at, .. }
            | Self::OptionList { at, .. }
            | Self::KeyGrid { at, .. }
            | Self::TextField { at, .. }
            | Self::Tabs { at, .. }
            | Self::ItemGrid { at, .. }
            | Self::ItemView { at, .. }
            | Self::Slots { at, .. }
            | Self::SlotGrid { at, .. }
            | Self::Crosshair { at, .. }
            | Self::Gauge { at, .. }
            | Self::Band { at, .. }
            | Self::Heading { at, .. }
            | Self::Swatches { at, .. }
            | Self::Tree { at, .. }
            | Self::Party { at, .. }
            | Self::Log { at, .. } => Some(*at),
        }
    }

    /// The id used for focus, models and HUD layout, if the node has one.
    pub fn id(&self) -> Option<&str> {
        match self {
            Self::Shade => None,
            Self::Panel { id, .. }
            | Self::Group { id, .. }
            | Self::Image { id, .. }
            | Self::Label { id, .. }
            | Self::Button { id, .. }
            | Self::Slider { id, .. }
            | Self::List { id, .. }
            | Self::OptionList { id, .. }
            | Self::KeyGrid { id, .. }
            | Self::TextField { id, .. }
            | Self::Tabs { id, .. }
            | Self::ItemGrid { id, .. }
            | Self::ItemView { id, .. }
            | Self::Slots { id, .. }
            | Self::SlotGrid { id, .. }
            | Self::Crosshair { id, .. }
            | Self::Gauge { id, .. }
            | Self::Band { id, .. }
            | Self::Heading { id, .. }
            | Self::Swatches { id, .. }
            | Self::Tree { id, .. }
            | Self::Party { id, .. }
            | Self::Log { id, .. } => Some(id),
        }
    }
}

impl ScreenDef {
    /// Offset (`at`) of the top-level element `id`, as written in the file.
    pub fn offset_of(&self, id: &str) -> Option<(i32, i32)> {
        self.root
            .iter()
            .find(|node| node.id() == Some(id))
            .and_then(Node::at)
    }

    /// Whether a `Group` named `id` is anywhere in the screen.
    pub fn has_group(&self, id: &str) -> bool {
        has_group(&self.root, id)
    }

    /// Translation keys of every fixed text, for the missing-translation test.
    pub fn translation_keys(&self) -> Vec<String> {
        let mut keys = Vec::new();
        collect_keys(&self.root, &mut keys);
        keys
    }
}

fn has_group(nodes: &[Node], wanted: &str) -> bool {
    nodes.iter().any(|node| match node {
        Node::Group { id, .. } if id == wanted => true,
        Node::Panel { children, .. } | Node::Group { children, .. } => has_group(children, wanted),
        _ => false,
    })
}

fn collect_keys(nodes: &[Node], keys: &mut Vec<String>) {
    for node in nodes {
        match node {
            Node::Panel { children, .. } | Node::Group { children, .. } => {
                collect_keys(children, keys)
            }
            Node::Label { text, .. } | Node::Button { text, .. } if !text.starts_with('@') => {
                keys.push(text.clone());
            }
            Node::TextField { placeholder, .. } => keys.push(placeholder.clone()),
            _ => {}
        }
    }
}

/// Size of one item slot, in interface pixels.
pub const SLOT: u32 = 20;
