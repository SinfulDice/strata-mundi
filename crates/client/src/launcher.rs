//! What the menus need from the program around the client: the saved worlds and a way
//! to start a server for one. The client never touches the files itself.

use crate::generation::{GenerationCatalog, GenerationError, MapSource};
use crate::settings::Settings;
use crate::ui::UiAssets;
use crate::world::ClientWorld;
use glam::DVec3;
use std::sync::Arc;
use std::thread::JoinHandle;
use strata_core::content::Content;
use strata_core::dimension::DimensionId;
use strata_protocol::{ClientConnection, NewWorld, WorldSummary};

/// A world being played: the connection to its server and the server's thread.
pub struct RunningWorld {
    pub connection: ClientConnection,
    pub server: JoinHandle<()>,
}

/// Why a world could not be started; each maps to a message on screen.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum LaunchError {
    /// Saved by another, incompatible version of the game.
    Incompatible,
    /// Missing, unreadable, or the disk refused to write.
    Unavailable,
    /// Generation settings the packs cannot make (a world type gone with its pack…).
    Settings(GenerationError),
}

impl LaunchError {
    /// Fluent message and its `id` argument.
    pub fn message(&self) -> (&'static str, Option<String>) {
        match self {
            Self::Incompatible => ("ui-error-incompatible", None),
            Self::Unavailable => ("ui-error-unavailable", None),
            Self::Settings(error) => (error.message, error.id.clone()),
        }
    }
}

/// Background of the title screen: a small generated world and where to look from.
pub struct Panorama {
    pub world: ClientWorld,
    pub center: DVec3,
    pub dimension: DimensionId,
}

pub trait Launcher {
    /// Saved worlds, most recently played first.
    fn worlds(&self) -> Vec<WorldSummary>;
    fn create(&mut self, world: NewWorld) -> Result<RunningWorld, LaunchError>;
    fn open(&mut self, id: &str) -> Result<RunningWorld, LaunchError>;
    fn delete(&mut self, id: &str) -> Result<(), LaunchError>;
    fn panorama(&self) -> Panorama;
    /// Settings changed: the next worlds start with them (threads, autosave, backups).
    fn configure(&mut self, settings: &Settings);
    /// A newer version, once the background check (if enabled) has found one.
    fn newer_version(&self) -> Option<String>;
    /// The game crashed last time and the player has not decided about the report yet.
    fn unreported_crash(&self) -> bool;
    /// Opens a pre-filled report of that crash in the browser (`report`), or forgets it.
    fn settle_crash(&mut self, report: bool);
    /// Asks the system to show a folder; `false` if it cannot even be asked.
    fn open_folder(&self, folder: &std::path::Path) -> bool;
    /// Resource packs that can be enabled, by folder name.
    fn resource_packs(&self) -> Vec<String>;
    /// Packs and interface files read again from disk, with the `enabled` resource packs
    /// (lowest priority first); `None` if they are unusable.
    fn reload_resources(&self, enabled: &[String]) -> Option<(Arc<Content>, UiAssets)>;
    /// World types and biomes offered on the creation screen.
    fn generation_catalog(&self) -> GenerationCatalog;
    /// Draws the maps of the generation editor (called from a background thread).
    fn map_source(&self) -> Arc<dyn MapSource>;
}
