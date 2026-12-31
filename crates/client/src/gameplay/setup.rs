//! A new session in the world, before the server's welcome.

use super::{ClientVitals, Gameplay};
use crate::camera::Camera;
use crate::crafting::ClientCrafting;
use crate::interaction::{BlockInfo, Interaction};
use crate::inventory::ClientInventory;
use crate::settings::ControlSettings;
use crate::streaming::WorldView;
use strata_core::coords::DEFAULT_WORLD_BORDER;
use strata_protocol::GameMode;

impl Gameplay {
    pub fn new(
        view: WorldView,
        camera: Camera,
        info: BlockInfo,
        controls: ControlSettings,
    ) -> Self {
        Self {
            view,
            seen: super::seen::Seen::new(camera.clone()),
            sneaking: false,
            camera,
            inventory: ClientInventory::default(),
            interaction: Interaction::default(),
            info,
            controls,
            camera_effects: true,
            hurt_shake: 100,
            cinematic: None,
            feedback: Vec::new(),
            dimension: None,
            day: None,
            day_cycle: None,
            biomes: Vec::new(),
            mode: GameMode::Creative,
            player: None,
            border: DEFAULT_WORLD_BORDER,
            container: None,
            container_opened: false,
            furnace_clock: Default::default(),
            crafting: ClientCrafting::default(),
            vitals: ClientVitals::default(),
            archery: Default::default(),
            death: None,
            discovery: Default::default(),
            knowledge: Default::default(),
            structural_integrity: None,
            reach: Default::default(),
            last_strike: None,
            sleeping: false,
            statistics: None,
            landmarks: Vec::new(),
            journal: Vec::new(),
            open_note: None,
            open_sign: None,
            seat: None,
            progress: Default::default(),
            creature_watch: None,
            companions: Default::default(),
            toasts: Default::default(),
        }
    }
}
