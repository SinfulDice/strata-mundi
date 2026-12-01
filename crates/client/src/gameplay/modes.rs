//! The game mode as the server told it, and what it changes on this side: flight,
//! going through blocks, what may be touched.

use super::Gameplay;
use strata_protocol::GameMode;

impl Gameplay {
    pub fn is_creative(&self) -> bool {
        self.mode == GameMode::Creative
    }

    pub fn mode(&self) -> GameMode {
        self.mode
    }

    /// The server changed the mode: flight, going through blocks, what may be touched.
    pub(crate) fn set_mode(&mut self, mode: GameMode) {
        self.mode = mode;
        self.inventory.creative = mode.is_creative();
        self.interaction.adventure = mode == GameMode::Adventure;
        if !mode.interacts() {
            self.interaction.target = None;
            self.interaction.mining.clear();
        }
        if let Some(player) = &mut self.player {
            player.movement.can_fly = mode.can_fly();
            player.movement.no_clip = mode == GameMode::Spectator;
            player.body.flying = match mode {
                GameMode::Spectator => true,
                GameMode::Creative => player.body.flying,
                GameMode::Survival | GameMode::Adventure => false,
            };
        }
    }
}
