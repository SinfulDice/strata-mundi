//! The death screen: what happened, the score, where the belongings went; respawn (in
//! hardcore: watch as a spectator), the statistics, or back to the title screen. Back
//! does not close it.

use super::Screens;
use super::menu::{Effect, Menu, Shared, UiAction};
use crate::gameplay::Gameplay;
use crate::ui::ScreenModel;
use strata_core::survival::DeathItems;
use strata_protocol::DeathView;

impl Screens {
    /// Shows the death screen while the player is dead (over any other menu), and takes
    /// it away once they are back.
    pub(super) fn follow_death(&mut self, game: Option<&Gameplay>) {
        let death = game.and_then(|game| game.death.as_ref());
        let shown = self.stack.iter().any(|menu| matches!(menu, Menu::Death(_)));
        match death {
            Some(death) if !shown => {
                self.stack.clear();
                self.stack.push(Menu::Death(Box::new(death.clone())));
                if death.hardcore {
                    self.stack.push(Menu::Statistics(Default::default()));
                }
                self.reset_focus();
            }
            None if shown => {
                self.stack.clear();
                self.reset_focus();
            }
            _ => {}
        }
    }
}

pub struct DeathModel<'a> {
    pub death: &'a DeathView,
    pub shared: Shared<'a>,
}

impl DeathModel<'_> {
    fn belongings(&self) -> String {
        let at = |pos: [i32; 3]| {
            [("x", pos[0]), ("y", pos[1]), ("z", pos[2])].map(|(name, v)| (name, v.to_string()))
        };
        let feet = self.death.position.map(|c| c.floor() as i32);
        match (self.death.items, self.death.tomb) {
            (DeathItems::Keep, _) => self.shared.tr("death-kept"),
            (DeathItems::Tomb, None) => self.shared.tr("death-nothing"),
            (DeathItems::Tomb, Some(tomb)) => self
                .shared
                .tr_with("death-tomb", &at([tomb.x, tomb.y, tomb.z])),
            _ => self.shared.tr_with("death-dropped", &at(feet)),
        }
    }
}

impl ScreenModel for DeathModel<'_> {
    fn text(&self, id: &str) -> Option<String> {
        match id {
            "title" if self.death.hardcore => Some(self.shared.tr("death-hardcore-title")),
            "title" => Some(self.shared.tr("death-title")),
            "message" => Some(self.shared.tr(&self.death.message)),
            "score" => Some(
                self.shared
                    .tr_with("death-score", &[("score", self.death.score.to_string())]),
            ),
            "belongings" => Some(self.belongings()),
            _ => None,
        }
    }

    fn shown(&self, id: &str) -> bool {
        match id {
            "alive" => !self.death.hardcore,
            "hardcore" => self.death.hardcore,
            _ => true,
        }
    }

    fn back(&mut self) -> bool {
        true
    }

    fn activate(&mut self, id: &str, _: usize) {
        let effect = match id {
            "respawn" if !self.death.hardcore => Effect::Action(UiAction::Respawn),
            // The server locks the world and leaves the player watching where they fell.
            "spectate" if self.death.hardcore => Effect::Action(UiAction::Respawn),
            "title_screen" => Effect::Action(UiAction::SaveAndQuit),
            "statistics" => {
                self.shared.effects.extend(Effect::statistics());
                return;
            }
            _ => return,
        };
        self.shared.effects.push(effect);
    }
}
