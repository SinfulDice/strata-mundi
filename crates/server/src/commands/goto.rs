//! `/goto me | away | stop | <x y z>`: sends the creatures around the player somewhere, to
//! watch how they find their way.

use super::{Console, coordinate};
use crate::ecs::{Aim, Entity};
use glam::DVec3;
use strata_protocol::commands::Feedback;

/// Creatures this near the player obey, in blocks.
const HEARD: f64 = 48.0;
/// Following the player, they stop this close; sent away, they go this far.
const CLOSE: f64 = 2.0;
const AWAY: f64 = 24.0;

impl Console<'_> {
    pub(super) fn goto(&mut self, args: &[&str]) -> Option<Feedback> {
        let feet = self.game.player_body()?.position;
        let aim = match args {
            ["stop"] => None,
            ["me"] => Some(Aim::Entity {
                entity: self.game.player,
                within: CLOSE,
            }),
            ["away"] => Some(Aim::Away {
                from: feet,
                distance: AWAY,
            }),
            [x, y, z] => Some(Aim::Place {
                at: DVec3::new(
                    coordinate(x, feet.x)?,
                    coordinate(y, feet.y)?,
                    coordinate(z, feet.z)?,
                ),
                within: 0.0,
            }),
            _ => return None,
        };
        if let Some(Aim::Place { at, .. }) = aim
            && !self.game.in_world(at)
        {
            return Some(Feedback::error("command-goto-outside", &[]));
        }
        let bodies = &self.game.ecs.bodies;
        let near = |entity: Entity| {
            (bodies.get(entity)).is_some_and(|body| body.position.distance(feet) <= HEARD)
        };
        let heard: Vec<Entity> = (self.game.ecs.mobs.iter())
            .map(|(entity, _)| entity)
            .filter(|&entity| near(entity))
            .collect();
        for &entity in &heard {
            self.game.order_mob(entity, aim.is_some());
            match aim {
                Some(aim) => self.game.mob_go(entity, aim, false),
                None => self.game.mob_stop(entity),
            }
        }
        let count = [("count", heard.len().to_string())];
        Some(Feedback::ok("command-goto-done", &count))
    }
}

#[cfg(test)]
#[path = "goto_tests.rs"]
mod tests;
