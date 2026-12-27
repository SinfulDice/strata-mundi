//! How closely each creature is simulated: fully near the player, thinking less often
//! farther away, asleep beyond. Only the mind and the searches of ways change: a body that
//! moves always moves at every tick, so nothing shows when a creature goes from one to
//! another.

use super::Game;
use crate::ecs::Entity;
use glam::DVec3;
use strata_core::path::Limits;
use strata_protocol::{MAX_CREATURE_DISTANCE, MIN_CREATURE_DISTANCE};

/// Asleep past so many times the distance of the full simulation.
const ASLEEP_PAST: f64 = 2.0;
/// Blocks farther before one is simulated less: walking along the limit changes nothing.
const MARGIN: f64 = 4.0;

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Default)]
pub enum Detail {
    #[default]
    Full,
    Simple,
    /// It comes to rest and stays there.
    Asleep,
}

impl Detail {
    fn at(away: f64, distance: f64) -> Self {
        if away <= distance {
            Self::Full
        } else if away <= distance * ASLEEP_PAST {
            Self::Simple
        } else {
            Self::Asleep
        }
    }

    /// Ticks between two thoughts.
    pub fn period(self) -> Option<u64> {
        match self {
            Self::Full => Some(2),
            Self::Simple => Some(10),
            Self::Asleep => None,
        }
    }

    /// Ticks at least between two searches of a creature after something that moves.
    pub(super) fn patience(self) -> u64 {
        match self {
            Self::Full => 10,
            _ => 40,
        }
    }

    pub(super) fn limits(self) -> Limits {
        match self {
            Self::Full => Limits {
                places: 2000,
                distance: 48.0,
            },
            _ => Limits {
                places: 600,
                distance: 32.0,
            },
        }
    }
}

impl Game {
    /// Blocks around the player within which creatures are fully simulated (setting).
    pub fn set_creature_distance(&mut self, distance: u32) {
        let distance = distance.clamp(MIN_CREATURE_DISTANCE, MAX_CREATURE_DISTANCE);
        self.creature_distance = f64::from(distance);
    }

    pub(super) fn settle_details(&mut self) {
        let Some(player) = self.player_body().map(|body| body.position) else {
            return;
        };
        for (entity, mob) in self.ecs.mobs.iter_mut() {
            let Some(body) = self.ecs.bodies.get(entity) else {
                continue;
            };
            let away = (body.position - player).with_y(0.0).length();
            let detail = Detail::at(away, self.creature_distance);
            if detail <= mob.detail {
                mob.detail = detail;
            } else {
                mob.detail = Detail::at(away - MARGIN, self.creature_distance).max(mob.detail);
            }
        }
    }

    /// The creatures whose turn it is to think this tick: spread out, and less often far
    /// from the player.
    pub fn thinkers(&self) -> Vec<Entity> {
        (self.ecs.mobs.iter())
            .filter(|(_, mob)| mob.awake)
            .filter(|(entity, mob)| {
                let turn = self.tick.wrapping_add(entity.index() as u64);
                let asleep = (self.ecs.thoughts.get(*entity)).is_some_and(|t| t.asleep.is_some());
                let period = match asleep {
                    true => mob.detail.max(Detail::Simple).period(),
                    false => mob.detail.period(),
                };
                period.is_some_and(|period| turn.is_multiple_of(period))
            })
            .map(|(entity, _)| entity)
            .collect()
    }

    pub(super) fn away_from_player(&self, position: DVec3) -> f64 {
        self.player_body()
            .map_or(0.0, |body| body.position.distance(position))
    }
}
