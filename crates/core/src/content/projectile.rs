//! What makes an entity something thrown (`projectile` in `entities/<name>.ron`): it flies,
//! falls, and hurts who it meets.

use crate::id::Identifier;
use crate::pack::PackError;
use crate::physics::GRAVITY;
use glam::DVec3;
use serde::Deserialize;
use std::path::Path;

#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(rename = "Projectile", deny_unknown_fields)]
pub struct ProjectileDef {
    /// Share of the usual gravity.
    #[serde(default = "one")]
    pub gravity: f64,
    /// Share of its speed lost each second.
    #[serde(default)]
    pub drag: f64,
    /// Seconds it flies at most.
    pub lifetime: f32,
    /// Seconds it stays planted in the block it hits; 0: it breaks there.
    #[serde(default)]
    pub stays: f32,
    #[serde(default = "attack")]
    pub damage_type: Identifier,
    /// Share of the push of a player's full blow.
    #[serde(default = "one")]
    pub knockback: f64,
}

fn one() -> f64 {
    1.0
}

fn attack() -> Identifier {
    Identifier::builtin("strata", "attack")
}

impl ProjectileDef {
    pub(super) fn is_right(&self, source: &Path, errors: &mut Vec<PackError>) -> bool {
        let right = (0.0..=4.0).contains(&self.gravity)
            && (0.0..1.0).contains(&self.drag)
            && (0.1..=60.0).contains(&self.lifetime)
            && (0.0..=600.0).contains(&self.stays)
            && (0.0..=10.0).contains(&self.knockback);
        if !right {
            errors.push(PackError::invalid(
                source,
                "projectile: gravity from 0 to 4, drag from 0 to below 1, lifetime from 0.1 \
                 to 60 seconds, stays from 0 to 600, knockback from 0 to 10",
            ));
        }
        right
    }

    /// Its speed after `seconds`, in blocks per second.
    pub fn slowed(&self, velocity: DVec3, seconds: f64) -> DVec3 {
        let kept = (1.0 - self.drag).powf(seconds);
        velocity * kept - DVec3::Y * GRAVITY * self.gravity * seconds
    }

    /// The speed to give it to hit, from `from`, someone at `to` who moves at `moves`: a
    /// little ahead of them, a little high. `None` out of its range.
    pub fn aimed(&self, from: DVec3, to: DVec3, moves: DVec3, speed: f64) -> Option<DVec3> {
        let mut flight = from.distance(to) / speed;
        let mut push = DVec3::ZERO;
        for _ in 0..4 {
            let fall = GRAVITY * self.gravity * flight * flight / 2.0;
            let away = to + moves * flight + DVec3::Y * fall - from;
            push = away.try_normalize()? * speed;
            // Slowed on its way, it takes longer.
            let slowness = 1.0 - (self.drag * flight / 2.0).min(0.5);
            flight = away.length() / (speed * slowness);
        }
        (flight <= f64::from(self.lifetime)).then_some(push)
    }
}
