//! Commands that jump to a stage of the game, to try things out: `/kit`, `/know`.

use super::{Console, identifier};
use strata_core::id::Identifier;
use strata_protocol::commands::Feedback;

impl Console<'_> {
    pub(super) fn kit(&mut self, args: &[&str]) -> Option<Feedback> {
        let [name] = args else {
            return None;
        };
        let loadouts = &self.content.loadouts;
        let id = identifier(name)?;
        let Some(loadout) = loadouts.get(&id) else {
            // As they may be typed: another pack's needs its namespace.
            let typed = |id: &Identifier| match id.namespace() {
                "strata" => id.name().to_owned(),
                _ => id.to_string(),
            };
            let kits: Vec<String> = loadouts.keys().map(typed).collect();
            let args = [("kit", id.to_string()), ("kits", kits.join(", "))];
            return Some(Feedback::error("command-kit-unknown", &args));
        };
        self.game.equip_loadout(loadout);
        let name = ("names", id.translation_key("loadout"));
        Some(Feedback::ok("command-kit-done", &[name]))
    }

    pub(super) fn know(&mut self, args: &[&str]) -> Option<Feedback> {
        let ["all"] = args else {
            return None;
        };
        let (recipes, items) = self.game.know_everything();
        let args = [
            ("recipes", recipes.to_string()),
            ("items", items.to_string()),
        ];
        Some(Feedback::ok("command-know-all", &args))
    }
}

#[cfg(test)]
#[path = "stages_tests.rs"]
mod tests;
