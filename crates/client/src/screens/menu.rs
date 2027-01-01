//! The menus that can be open, what they ask of the rest of the client, and the model
//! answering for each one.

use super::console::{ConsoleLog, ConsoleModel, ConsoleState};
use super::creation::{
    CreateForm, CreateModel, GenerationModel, GenerationSources, Page, WorldOptionsModel,
};
use super::death::DeathModel;
use super::editor::EditorModel;
use super::inventory::{InventoryModel, InventoryState};
use super::journal::{JournalModel, JournalParts, JournalState, Place};
use super::options::{OptionsModel, OptionsState};
use super::pause::{CrashModel, NoticeModel, PauseModel};
use super::skin::{SkinModel, SkinState};
use super::slots::{SlotsModel, SlotsState};
use super::title::TitleModel;
use super::worlds::{ConfirmModel, WorldsModel};
use crate::crafting::ClientCrafting;
use crate::gameplay::Gameplay;
use crate::input::Action;
use crate::inventory::ClientInventory;
use crate::settings::Settings;
use crate::skins::Wardrobe;
use crate::ui::{Rect, ScreenDef, ScreenDefs, ScreenModel};
use strata_core::content::Content;
use strata_core::coords::BlockPos;
use strata_core::id::Identifier;
use strata_core::knowledge::ItemKnowledge;
use strata_core::sign_text::SignText;
use strata_protocol::EffectView;
use strata_protocol::{NewWorld, OpenedContainer, WorldSummary};

/// Outside a game (and in tests), nothing is hidden.
static ALL_KNOWN: ItemKnowledge = ItemKnowledge {
    studied: std::collections::BTreeSet::new(),
    all: true,
};

pub enum Menu {
    Title,
    Worlds {
        selected: Option<usize>,
        scroll: usize,
    },
    CreateWorld(Box<CreateForm>),
    ConfirmDelete {
        id: String,
        name: String,
    },
    Pause,
    Options(OptionsState),
    /// Creative inventory: every item.
    Inventory(InventoryState),
    /// Survival inventory, or a container with the player's slots.
    Slots(SlotsState),
    HudEditor {
        selected: Option<String>,
    },
    Notice {
        key: &'static str,
        /// The message's `id` argument (an unknown world type…).
        id: Option<String>,
    },
    /// The game crashed last time: report it or not.
    Crash,
    Console(ConsoleState),
    /// What the player has learnt: the recipe book first.
    Journal(JournalState),
    /// The player died.
    Death(Box<strata_protocol::DeathView>),
    Statistics(super::statistics::StatisticsState),
    /// The progress tree, by tab.
    Advancements(super::advancements::AdvancementsState),
    /// A book in hand, read or written.
    Book(super::book::BookState),
    /// A sign being written.
    Sign(super::sign::SignState),
    /// What the player looks like.
    Skin(SkinState),
    /// The wheel of orders for the companions.
    Orders(super::orders::OrdersState),
}

impl Menu {
    pub fn def<'a>(&self, defs: &'a ScreenDefs) -> &'a ScreenDef {
        match self {
            Self::Title => &defs.title,
            Self::Worlds { .. } => &defs.worlds,
            Self::CreateWorld(form) => match form.page {
                Page::Generation => &defs.world_generation,
                Page::Options => &defs.world_options,
                Page::Main => &defs.create_world,
            },
            Self::ConfirmDelete { .. } => &defs.confirm_delete,
            Self::Pause => &defs.pause,
            Self::Options(_) => &defs.options,
            Self::Inventory(_) => &defs.inventory,
            Self::Slots(_) => &defs.slots,
            Self::HudEditor { .. } => &defs.hud_editor,
            Self::Notice { .. } => &defs.notice,
            Self::Crash => &defs.crash,
            Self::Console(_) => &defs.console,
            Self::Journal(_) => &defs.journal,
            Self::Death(_) => &defs.death,
            Self::Statistics(_) => &defs.statistics,
            Self::Advancements(_) => &defs.advancements,
            Self::Book(_) => &defs.book,
            Self::Sign(_) => &defs.sign,
            Self::Skin(_) => &defs.skin,
            Self::Orders(_) => &defs.orders,
        }
    }

    /// The pause menu always stops the world; others only with "pause in all menus".
    pub fn pauses(&self, settings: &Settings) -> bool {
        matches!(self, Self::Pause) || settings.interface.pause_in_menus
    }
}

/// What a menu asks for after an input.
pub enum Effect {
    Push(Menu),
    Pop,
    /// Back to the game (in a world) or to the title screen.
    CloseAll,
    /// Interface settings changed: apply and write them.
    SettingsChanged,
    Action(UiAction),
    /// Nothing focused any more (the widgets on screen changed).
    ClearFocus,
    /// Text for the clipboard.
    Copy(String),
    /// The clipboard's text, for the model's `paste` on this field.
    Paste(String),
}

impl Effect {
    /// Opens the statistics screen, asking the server for them.
    pub fn statistics() -> [Self; 2] {
        [
            Self::Push(Menu::Statistics(Default::default())),
            Self::Action(UiAction::AskStatistics),
        ]
    }
}

/// Requests only the session can carry out (they need the launcher or the server).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum UiAction {
    ShowWorlds,
    Play(String),
    Create(NewWorld),
    Delete(String),
    SaveAndQuit,
    Quit,
    /// Open a pre-filled report of the last crash (true) or forget it (false).
    SettleCrash(bool),
    /// A console line for the server, without the `/`.
    Command(String),
    PlayCinematic(Identifier),
    /// Back from the death screen.
    Respawn,
    /// The statistics screen opened: ask the server for them.
    AskStatistics,
    /// Lists the skins folder, reads the skin worn again and puts it on.
    RefreshSkins,
    /// Puts the skin worn on again, as last read.
    WearSkin,
    OpenSkinFolder,
    ExportSkinTemplate,
    /// An order to the companions, or a call.
    Companions(strata_protocol::CompanionRequest),
    WriteSign {
        pos: BlockPos,
        text: SignText,
    },
}

/// What every model may read or change besides its own state.
pub struct Shared<'a> {
    pub content: &'a Content,
    pub settings: &'a mut Settings,
    pub worlds: &'a [WorldSummary],
    /// Atlas place of each world's capture, in list order.
    pub icons: &'a [Option<Rect>],
    pub inventory: Option<&'a mut ClientInventory>,
    /// The container the player opened.
    pub container: Option<&'a OpenedContainer>,
    /// The crafting grid and the recipes known.
    pub crafting: Option<&'a ClientCrafting>,
    /// The player's experience level; none where prices are not paid (creative).
    pub levels: Option<u32>,
    /// The focused element (id, index), for models that describe it.
    pub focus: Option<(String, usize)>,
    /// Keyboard and gamepad labels of an action's bindings.
    pub key_labels: &'a dyn Fn(Action) -> (String, String),
    /// A newer version of the game, for the title screen.
    pub newer_version: Option<&'a str>,
    pub console: &'a ConsoleLog,
    /// Resource packs that can be enabled.
    pub packs: &'a [String],
    pub generation: &'a GenerationSources,
    /// The player's statistics, once the server sent them.
    pub statistics: Option<&'a strata_core::stats::Statistics>,
    /// The items whose statistics show.
    pub knowledge: Option<&'a ItemKnowledge>,
    /// On the player now.
    pub bears: &'a [EffectView],
    /// The landmarks and where the player is (the journal's places).
    pub places: Places<'a>,
    /// The progress tree, and whether the player is in creative (everything shows).
    pub progress: Option<(&'a strata_protocol::ProgressView, bool)>,
    /// The player's own look.
    pub wardrobe: &'a mut Wardrobe,
    pub effects: &'a mut Vec<Effect>,
}

impl Shared<'_> {
    pub fn tr(&self, key: &str) -> String {
        self.content
            .translations
            .text(&self.settings.interface.language, key)
    }

    pub fn tr_with(&self, key: &str, args: &[(&str, String)]) -> String {
        self.content
            .translations
            .text_with(&self.settings.interface.language, key, args)
    }
}

/// What the menus use of the game.
pub struct GameParts<'a> {
    pub inventory: Option<&'a mut ClientInventory>,
    pub container: Option<&'a OpenedContainer>,
    pub crafting: Option<&'a ClientCrafting>,
    pub levels: Option<u32>,
    pub statistics: Option<&'a strata_core::stats::Statistics>,
    pub knowledge: Option<&'a ItemKnowledge>,
    /// On the player now.
    pub bears: &'a [EffectView],
    pub places: Places<'a>,
    pub progress: Option<(&'a strata_protocol::ProgressView, bool)>,
}

/// What the journal shows of the world: the landmarks and the player's position (their
/// distances are worked out only while the journal is open), and the notes read.
#[derive(Clone, Copy, Default)]
pub struct Places<'a> {
    pub landmarks: &'a [strata_protocol::Landmark],
    pub from: glam::DVec3,
    pub notes: &'a [strata_core::id::Identifier],
}

/// The parts of the game the menus use: the inventory, the open container, crafting.
pub fn game_parts(game: Option<&mut Gameplay>) -> GameParts<'_> {
    match game {
        Some(game) => {
            let level = game.vitals.view.as_ref().map_or(0, |v| v.experience.level);
            GameParts {
                knowledge: Some(&game.knowledge),
                bears: (game.vitals.view.as_ref()).map_or(&[], |view| &view.effects),
                places: Places {
                    landmarks: &game.landmarks,
                    from: game.camera.position,
                    notes: &game.journal,
                },
                levels: (!game.is_creative()).then_some(level),
                progress: Some((&game.progress, game.is_creative())),
                inventory: Some(&mut game.inventory),
                container: game.container.as_ref(),
                crafting: Some(&game.crafting),
                statistics: game.statistics.as_ref(),
            }
        }
        None => GameParts {
            inventory: None,
            container: None,
            crafting: None,
            levels: None,
            statistics: None,
            knowledge: None,
            bears: &[],
            places: Places::default(),
            progress: None,
        },
    }
}

/// A model with nothing to show (a menu that needs a world, opened without one).
struct Empty;

impl ScreenModel for Empty {}

pub fn model<'a>(menu: &'a mut Menu, shared: Shared<'a>) -> Box<dyn ScreenModel + 'a> {
    match menu {
        Menu::Title => Box::new(TitleModel { shared }),
        Menu::Worlds { selected, scroll } => Box::new(WorldsModel {
            selected,
            scroll,
            shared,
        }),
        Menu::CreateWorld(form) => match form.page {
            Page::Generation => Box::new(GenerationModel { form, shared }),
            Page::Options => Box::new(WorldOptionsModel { form, shared }),
            Page::Main => Box::new(CreateModel { form, shared }),
        },
        Menu::ConfirmDelete { id, name } => Box::new(ConfirmModel { id, name, shared }),
        Menu::Pause => Box::new(PauseModel { shared }),
        Menu::Options(state) => Box::new(OptionsModel {
            state,
            key_labels: shared.key_labels,
            shared,
        }),
        Menu::HudEditor { selected } => Box::new(EditorModel { selected, shared }),
        Menu::Notice { key, id } => Box::new(NoticeModel { key, id, shared }),
        Menu::Crash => Box::new(CrashModel { shared }),
        Menu::Console(state) => Box::new(ConsoleModel {
            state,
            log: shared.console,
            shared,
        }),
        Menu::Inventory(state) => match shared.inventory {
            Some(hotbar) => Box::new(InventoryModel::new(
                state,
                hotbar,
                shared.content,
                &shared.settings.interface.language,
            )),
            None => Box::new(Empty),
        },
        Menu::Slots(state) => match shared.inventory {
            Some(inventory) => Box::new(SlotsModel {
                state,
                inventory,
                container: shared.container,
                crafting: shared.crafting,
                levels: shared.levels,
                knowledge: shared.knowledge.unwrap_or(&ALL_KNOWN),
                bears: shared.bears,
                effects: shared.effects,
                content: shared.content,
                language: &shared.settings.interface.language,
            }),
            None => Box::new(Empty),
        },
        Menu::Death(death) => Box::new(DeathModel { death, shared }),
        Menu::Statistics(state) => Box::new(super::statistics::StatisticsModel {
            state,
            stats: shared.statistics,
            shared,
        }),
        Menu::Book(state) => Box::new(super::book::BookModel { state, shared }),
        Menu::Skin(state) => Box::new(SkinModel { state, shared }),
        Menu::Orders(state) => Box::new(super::orders::OrdersModel { state, shared }),
        Menu::Sign(state) => Box::new(super::sign::SignModel { state, shared }),
        Menu::Advancements(state) => Box::new(super::advancements::AdvancementsModel {
            state,
            progress: shared.progress,
            shared,
        }),
        Menu::Journal(state) => Box::new(JournalModel::new(
            state,
            JournalParts {
                inventory: shared.inventory,
                crafting: shared.crafting,
                knowledge: shared.knowledge.unwrap_or(&ALL_KNOWN),
                heads: shared.progress.map_or(&[], |(seen, _)| &seen.heads),
                places: Place::all(shared.places.landmarks, shared.places.from),
                notes: shared.places.notes,
            },
            shared.content,
            &shared.settings.interface.language,
            shared.effects,
        )),
    }
}
