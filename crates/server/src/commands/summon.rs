//! `/summon <species> [x y z]`: a creature at the player's feet, or at a place.

use super::{Console, coordinate, identifier};
use glam::DVec3;
use strata_protocol::commands::Feedback;

impl Console<'_> {
    pub(super) fn summon(&mut self, args: &[&str]) -> Option<Feedback> {
        let (name, place) = args.split_first()?;
        let feet = self.game.player_body()?.position;
        let place = match place {
            [] => feet,
            [x, y, z] => DVec3::new(
                coordinate(x, feet.x)?,
                coordinate(y, feet.y)?,
                coordinate(z, feet.z)?,
            ),
            _ => return None,
        };
        let id = identifier(name)?;
        let species = (self.content.entities.key(&id)).filter(|&kind| {
            self.content
                .entities
                .get(kind)
                .is_some_and(|e| e.mob.is_some())
        });
        let Some(species) = species else {
            let unknown = [("species", id.to_string())];
            return Some(Feedback::error("command-summon-unknown", &unknown));
        };
        let yaw = self.game.look()[0];
        Some(match self.game.spawn_mob(species, place, yaw) {
            Some(_) => {
                let name = ("names", id.translation_key("entity"));
                Feedback::ok("command-summon-done", &[name])
            }
            None => Feedback::error("command-summon-refused", &[]),
        })
    }
}

#[cfg(test)]
#[path = "summon_tests.rs"]
mod tests;
