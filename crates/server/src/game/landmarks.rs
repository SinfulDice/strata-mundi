//! The places the client's heading strip and compass point at: the world's spawn point
//! and the player's bed, sent on arrival and whenever one changes.

use super::Game;
use glam::DVec3;
use strata_core::id::Identifier;
use strata_protocol::{Landmark, ServerMessage};

pub const SPAWN: (&str, &str) = ("strata", "spawn");
pub const BED: (&str, &str) = ("strata", "bed");

impl Game {
    /// The player's landmarks in their dimension.
    pub fn landmarks(&self) -> Vec<Landmark> {
        let bed = self
            .bed()
            .map(|foot| DVec3::new(f64::from(foot.x), f64::from(foot.y), f64::from(foot.z)) + 0.5);
        let places = [(SPAWN, Some(self.spawn)), (BED, bed)];
        places
            .into_iter()
            .filter_map(|((space, name), at)| {
                Some(Landmark {
                    kind: Identifier::new(space, name).ok()?,
                    position: at?.to_array(),
                })
            })
            .collect()
    }

    /// Sends the landmarks if they changed since the client last had them.
    pub(super) fn send_landmarks(&mut self) {
        let now = self.landmarks();
        if self.landmarks_sent.as_ref() != Some(&now) {
            self.messages.push(ServerMessage::Landmarks(now.clone()));
            self.landmarks_sent = Some(now);
        }
    }
}
