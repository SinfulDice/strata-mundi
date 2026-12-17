//! The places the client's heading strip and compass point at: the world's spawn point,
//! the player's bed, the starting camp and the places marked by maps, sent on arrival
//! and whenever one changes.

use super::Game;
use glam::DVec3;
use strata_core::coords::BlockPos;
use strata_core::id::Identifier;
use strata_protocol::{COMPASS_TARGETS, Landmark, ServerMessage};

const SPAWN: (&str, &str) = COMPASS_TARGETS[0];
const BED: (&str, &str) = COMPASS_TARGETS[1];
const CAMP: (&str, &str) = ("strata", "camp");
const MARKED: (&str, &str) = ("strata", "marked");

fn centre(pos: BlockPos) -> DVec3 {
    DVec3::new(f64::from(pos.x), f64::from(pos.y), f64::from(pos.z)) + 0.5
}

impl Game {
    /// The player's landmarks in their dimension.
    pub fn landmarks(&self) -> Vec<Landmark> {
        let bed = self.bed().map(centre);
        let spawn_here = self.spawn_dimension.is_none() || self.spawn_dimension == self.dimension;
        let spawn = spawn_here.then_some(self.spawn);
        let camp = self.camp_tent_here().map(centre);
        let marks = self.marks_here().map(|pos| (MARKED, Some(centre(pos))));
        let places = [(SPAWN, spawn), (BED, bed), (CAMP, camp)];
        (places.into_iter().chain(marks))
            .filter_map(|((space, name), at)| {
                Some(Landmark {
                    kind: Identifier::new(space, name).ok()?,
                    position: at?.to_array(),
                })
            })
            .collect()
    }

    /// Sends the landmarks if the spawn point, the bed or the dimension moved and they
    /// changed since the client last had them.
    pub(super) fn send_landmarks(&mut self) {
        if !std::mem::take(&mut self.landmarks_stale) {
            return;
        }
        let now = self.landmarks();
        if self.landmarks_sent.as_ref() != Some(&now) {
            self.messages.push(ServerMessage::Landmarks(now.clone()));
            self.landmarks_sent = Some(now);
        }
    }
}
