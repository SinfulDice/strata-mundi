//! Game modes, each player's own: creative (flies, builds without counting, knows all),
//! survival, adventure (breaks and places only the blocks the packs mark) and spectator
//! (flies through everything, touches nothing). Hardcore after a death locks the player
//! in spectator.

use super::Game;
use strata_core::content::{BlockId, ItemAction};
use strata_core::discovery::Discovery;
use strata_protocol::{GameMode, ServerMessage, WorldAction};

impl Game {
    /// Changes the player's mode; refused once a hardcore world is locked (spectator
    /// only).
    pub fn set_mode(&mut self, mode: GameMode) -> bool {
        if self.locked && mode != GameMode::Spectator {
            return false;
        }
        let Some(control) = self.ecs.controls.get_mut(self.player) else {
            return false;
        };
        control.mode = mode;
        control.movement.can_fly = mode.can_fly();
        control.movement.no_clip = mode == GameMode::Spectator;
        if let Some(body) = self.ecs.bodies.get_mut(self.player) {
            body.flying = match mode {
                GameMode::Spectator => true,
                GameMode::Creative => body.flying,
                GameMode::Survival | GameMode::Adventure => false,
            };
        }
        if !mode.interacts() {
            self.let_go();
        }
        if mode.invulnerable() {
            self.shed_harm(self.player);
        }
        self.messages.push(ServerMessage::Mode(mode));
        self.recipes_changed();
        self.send_discovery();
        self.resume_progress();
        true
    }

    /// Lets go of everything in hand or under way, as at death: a spectator touches
    /// nothing.
    fn let_go(&mut self) {
        self.close_container();
        self.leave_mount(self.player);
        self.wake_up();
        self.stop_break();
        if let Some(control) = self.ecs.controls.get_mut(self.player) {
            control.using = None;
            control.pending.clear();
        }
    }

    pub fn mode(&self) -> GameMode {
        self.ecs
            .controls
            .get(self.player)
            .map_or(GameMode::Creative, |c| c.mode)
    }

    pub fn is_creative(&self) -> bool {
        self.mode().is_creative()
    }

    /// Hardcore and dead: the player becomes a spectator for good.
    pub fn lock(&mut self) {
        self.set_mode(GameMode::Spectator);
        self.locked = true;
    }

    pub fn is_locked(&self) -> bool {
        self.locked
    }

    /// Something that must reach the disk at once happened (a hardcore death): `true`
    /// once, then the server saves.
    pub fn take_save_due(&mut self) -> bool {
        std::mem::take(&mut self.save_due)
    }

    /// World options: what is learnt by playing besides recipes.
    pub fn set_discovery(&mut self, discovery: Discovery) {
        self.discovery = discovery;
        self.send_discovery();
    }

    /// What this player still discovers: nothing in creative.
    pub fn discovery(&self) -> Discovery {
        if self.is_creative() {
            Discovery::ALL_KNOWN
        } else {
            self.discovery
        }
    }

    fn send_discovery(&mut self) {
        let discovery = self.discovery();
        self.messages.push(ServerMessage::Discovery(discovery));
        self.send_journal(None);
    }

    /// World option: seconds items stay on the ground (`None`: as the packs say).
    pub fn set_item_lifetime(&mut self, seconds: Option<u32>) {
        self.item_lifetime = seconds;
    }

    /// Adventure only breaks the blocks the packs mark; the other modes any (survival
    /// still needs the right tool and time).
    pub(super) fn may_break(&self, block: BlockId) -> bool {
        match self.mode() {
            GameMode::Adventure => self.rules.adventure.may_break(block),
            mode => mode.interacts(),
        }
    }

    pub(super) fn may_place(&self, block: BlockId) -> bool {
        match self.mode() {
            GameMode::Adventure => self.rules.adventure.may_place(block),
            mode => mode.interacts(),
        }
    }

    /// Whether the mode lets the click through at all: a spectator acts on nothing,
    /// adventure neither pours, takes up nor lights (the blocks themselves are checked
    /// where they are broken and placed).
    pub(super) fn mode_allows(&self, action: WorldAction) -> bool {
        match self.mode() {
            GameMode::Spectator => false,
            GameMode::Adventure => match action {
                WorldAction::Use { item, .. } => !matches!(
                    self.rules.item_action(item),
                    Some(ItemAction::PlaceFluid(_) | ItemAction::TakeFluid | ItemAction::Ignite(_))
                ),
                _ => true,
            },
            GameMode::Creative | GameMode::Survival => true,
        }
    }
}
