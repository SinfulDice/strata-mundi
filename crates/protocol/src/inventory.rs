//! Inventory intents: the client says where it clicked, the server applies the rules
//! (`strata_core::inventory`) and sends the new state back.

use serde::{Deserialize, Serialize};
use strata_core::book::MAX_PAGES;
use strata_core::companion_gear::Deed;
use strata_core::content::{BlockId, EntityTypeId, EquipSlot, ItemId, RecipeId};
use strata_core::coords::BlockPos;
use strata_core::inventory::{Area, Click, Container, ItemStack, SlotRef, SortOrder};

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub enum InventoryRequest {
    /// Hotbar slot in hand.
    Select(u8),
    Click {
        slot: SlotRef,
        click: Click,
    },
    /// The inventory or container screen closed: the carried stack goes back.
    Close,
    /// Sorts the main slots (`Area::Player`) or the open container. Names are in
    /// `language` (sorting by name).
    Sort {
        area: Area,
        order: SortOrder,
        language: String,
    },
    ToggleLock(u16),
    /// Shows or hides a piece worn (looks only).
    HidePiece {
        piece: EquipSlot,
        hidden: bool,
    },
    /// Unlocked main-slot stacks go into the chests around that already hold such items.
    QuickDeposit,
    /// Creative only: put any stack in a slot (or empty it).
    CreativeSet {
        index: u16,
        stack: Option<ItemStack>,
    },
    /// Throw the stack in hand: one item, or all of it.
    DropSelected {
        whole: bool,
    },
    /// The recipe book: lay a known recipe in the crafting grid with the inventory's
    /// items, once or (`all`) as many times as possible.
    FillRecipe {
        recipe: RecipeId,
        all: bool,
    },
    /// The stonecutter: cut what lies in its cell with this recipe (an index in
    /// `Cooking::cuttings`).
    ChooseCut(u16),
    /// The anvil: the upgrade to put next (an index in `Upgrades::list`), or none to
    /// repair.
    ChooseUpgrade(Option<u16>),
    /// The harness and the load of the mount under the player.
    OpenMount,
    /// The hammer in hand breaks this area of those it unlocked (smallest first).
    ChooseArea(u8),
    /// The filter of the upgrade in slot `slot` of the open container lists `item` in
    /// cell `cell` (or nothing); without a cell, it switches between allowing and
    /// refusing what it lists.
    SetFilter {
        slot: u16,
        cell: Option<u8>,
        item: Option<ItemId>,
    },
    /// Opens the bag in this player slot (the back, the hand).
    OpenBag(u16),
    /// The open bag's tank and the carried bucket: a full one pours in, an empty one
    /// fills.
    Tank,
    /// The compass in this player slot (the hand or the off hand) points to this kind of
    /// landmark from now on.
    TurnCompass {
        slot: u16,
        target: strata_core::id::Identifier,
    },
    /// Read the recipe page in this player slot (the hand or the off hand): its recipes go
    /// in the journal and the page is used up.
    ReadPage {
        slot: u16,
    },
    /// Read the note in this player slot (the hand or the off hand): its message goes in
    /// the journal, and the place it marks onto the heading strip. The note is kept.
    ReadNote {
        slot: u16,
    },
    /// The study table: study what lies in its cell.
    Study,
    /// The pages of the writable book in this player slot (the hand or the off hand);
    /// with a title, it is signed (the server writes the player's name as its author)
    /// and becomes read only. At most `MAX_PAGES` pages are read; the server bounds the
    /// rest of the text.
    WriteBook {
        slot: u16,
        #[serde(deserialize_with = "bounded_pages")]
        pages: Vec<String>,
        sign: Option<String>,
    },
}

/// The first `MAX_PAGES` pages of a message; the others are read without being kept,
/// so a forged message cannot make the server hold an unbounded book.
fn bounded_pages<'de, D: serde::Deserializer<'de>>(
    deserializer: D,
) -> Result<Vec<String>, D::Error> {
    struct Pages;
    impl<'de> serde::de::Visitor<'de> for Pages {
        type Value = Vec<String>;

        fn expecting(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
            f.write_str("the pages of a book")
        }

        fn visit_seq<A: serde::de::SeqAccess<'de>>(
            self,
            mut seq: A,
        ) -> Result<Self::Value, A::Error> {
            let mut pages = Vec::new();
            while pages.len() < MAX_PAGES {
                match seq.next_element::<String>()? {
                    Some(page) => pages.push(page),
                    None => return Ok(pages),
                }
            }
            // Read and let go one by one (formats like postcard cannot skip unread).
            while seq.next_element::<String>()?.is_some() {}
            Ok(pages)
        }
    }
    deserializer.deserialize_seq(Pages)
}

/// A container the player opened, as the screen shows it.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct OpenedContainer {
    /// The block clicked (its name is the screen's title).
    pub block: BlockId,
    pub pos: BlockPos,
    /// Both halves of a double chest, in order, then the upgrade slots of each half.
    pub contents: Container,
    /// Index in `contents` of the first upgrade slot.
    pub upgrades_at: u16,
    /// A furnace's fire and cooking (`ServerMessage::Furnace` keeps it up to date).
    pub furnace: Option<FurnaceView>,
    /// The bag opened (carried, or put down): its name is the title.
    pub bag: Option<ItemId>,
    /// Its tank, if it has a tank upgrade (`ServerMessage::Tank` keeps it up to date).
    pub tank: Option<TankView>,
    /// The mount whose load and harness are shown: its places are the upgrade slots.
    pub mount: Option<MountSheet>,
}

/// What the player knows of a mount or a companion: speed in blocks per second, jump in blocks, health.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct MountSheet {
    pub kind: EntityTypeId,
    pub speed: Option<f32>,
    pub jump: Option<f32>,
    pub health: Option<f32>,
    /// For one that is not ridden.
    pub companion: Option<CompanionSheet>,
}

/// What a companion is worth with what it wears; nothing for what is not known yet.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct CompanionSheet {
    pub protection: Option<u16>,
    pub deeds: Vec<(Deed, Option<f32>)>,
}

/// A bag's tank as its screen shows it.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct TankView {
    /// The full bucket its liquid comes in; `None` when empty.
    pub bucket: Option<ItemId>,
    pub buckets: u16,
    pub capacity: u16,
}

/// The player's crafting grid, as the screen shows it.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct CraftingView {
    /// 2 in the inventory, 3 at a crafting table.
    pub side: u8,
    pub grid: Container,
    /// What taking the result would give.
    pub result: Option<ItemStack>,
    /// The items laid are part of a recipe not known yet.
    pub hint: bool,
    /// The work station opened (its name is the screen's title).
    pub station: Option<(BlockId, BlockPos)>,
    /// At a stonecutter: what the item laid can become (recipe index, result), and the
    /// one chosen.
    pub cuts: Vec<(u16, ItemStack)>,
    /// The cutting chosen, or at an anvil the upgrade chosen (an index in
    /// `Upgrades::list`; none: repair).
    pub chosen: Option<u16>,
    /// At an anvil: the experience taking the result costs.
    pub cost: Option<u32>,
    /// At a study table: what studying the item laid would reveal.
    #[serde(default)]
    pub study: Option<StudyView>,
}

/// What a study table would reveal of the item in its cell.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct StudyView {
    /// Recipes making the item, not known yet.
    pub recipes: Vec<RecipeId>,
    /// Its statistics are not known yet.
    pub stats: bool,
    /// Studying destroys it (a rare item).
    pub consumed: bool,
}

impl StudyView {
    pub fn reveals_anything(&self) -> bool {
        self.stats || !self.recipes.is_empty()
    }
}

/// The open furnace's fire and cooking, for its flame and arrow.
#[derive(Debug, Clone, Copy, PartialEq, Default, Serialize, Deserialize)]
pub struct FurnaceView {
    pub burn_left: u32,
    pub burn_total: u32,
    pub progress: u32,
    /// Ticks the item in the input takes (0: nothing to cook).
    pub cook_time: u32,
    /// Seconds a usual cooking (10 s in a stone furnace) takes here.
    pub seconds: f32,
    /// Cookings the packs' reference fuel (coal) gives here.
    pub per_coal: Option<f32>,
}

impl FurnaceView {
    /// Fraction of the fuel left, 0 to 1.
    pub fn flame(&self) -> f32 {
        fraction(self.burn_left, self.burn_total)
    }

    /// Fraction of the cooking done, 0 to 1.
    pub fn arrow(&self) -> f32 {
        fraction(self.progress, self.cook_time)
    }

    /// The view one tick later if nothing but time changes: the fire burns down, the
    /// cooking goes on (and starts again once done), or cools when the fire is out. The
    /// server sends a view only when the furnace leaves this course; the client follows
    /// it in between.
    pub fn advanced(mut self) -> Self {
        if self.burn_left == 0 {
            self.progress = self.progress.saturating_sub(2);
            return self;
        }
        self.burn_left -= 1;
        self.progress = match self.cook_time {
            0 => 0,
            time if self.progress + 1 >= time => 0,
            _ => self.progress + 1,
        };
        self
    }
}

fn fraction(part: u32, whole: u32) -> f32 {
    if whole == 0 {
        return 0.0;
    }
    (part as f32 / whole as f32).clamp(0.0, 1.0)
}
