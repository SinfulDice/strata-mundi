//! The player's statistics: counted where things happen (blows, deaths, blocks), and
//! each tick for the time played and the distances, by how the player moved.

use super::Game;
use glam::DVec3;
use strata_core::content::{BlockId, ItemId};
use strata_core::stats::{Statistics, centimetres, health_tenths};
use strata_core::survival::engine;
use strata_protocol::ServerMessage;

impl Game {
    pub fn statistics(&self) -> &Statistics {
        &self.stats
    }

    pub fn set_statistics(&mut self, stats: Statistics) {
        self.stats = stats;
    }

    /// Sends the statistics (the screen asked for them, or a hardcore death).
    pub fn send_statistics(&mut self) {
        self.messages
            .push(ServerMessage::Statistics(Box::new(self.stats.clone())));
    }

    pub(super) fn count(&mut self, stat: &'static str, amount: u64) {
        self.stats.add(&engine(stat), amount);
    }

    pub(super) fn count_health(&mut self, stat: &'static str, points: f32) {
        self.count(stat, health_tenths(points));
    }

    pub(super) fn count_block(&mut self, stat: &'static str, block: BlockId) {
        if let Some(name) = self.rules.block_name(block).cloned() {
            self.stats.add_for(&engine(stat), &name, 1);
        }
    }

    pub(super) fn count_item(&mut self, stat: &'static str, item: ItemId, amount: u64) {
        if let Some(name) = self.rules.items().identifier(item).cloned() {
            self.stats.add_for(&engine(stat), &name, amount);
        }
    }

    /// The time played, the jumps, and the way from `before` to where the player is now,
    /// by how they went (mount, boat, flight, swimming, sprint, sneaking, walking, falling).
    pub(super) fn count_moves(&mut self, before: Option<DVec3>) {
        self.count("play_time", 1);
        if self.is_dead() {
            return;
        }
        let (Some(before), Some(body)) = (before, self.player_body().copied()) else {
            return;
        };
        let Some(control) = self.ecs.controls.get(self.player) else {
            return;
        };
        let effort = control.exertion;
        let sneaking = control.sneaking;
        let riding = self.is_riding();
        let delta = body.position - before;
        let across = centimetres(delta.with_y(0.0).length());
        let stat = if self.ridden().is_some() {
            "ridden"
        } else if riding {
            "boated"
        } else if body.flying {
            "flown"
        } else if effort.swum > 0.0 {
            "swum"
        } else if effort.sprint_ticks > 0 {
            "sprinted"
        } else if sneaking {
            "crouched"
        } else {
            "walked"
        };
        self.count(stat, across);
        if delta.y < 0.0 && !riding && !body.flying {
            self.count("fallen", centimetres(-delta.y));
        }
        self.count(
            "jumps",
            u64::from(effort.jumps) + u64::from(effort.sprint_jumps),
        );
    }
}
