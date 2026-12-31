//! What creatures do for others: an effect given to a friend, foes drawn on oneself, things
//! brought back. Distances in blocks, times in seconds.

use super::brick::{MAX_SEARCH, MAX_SECONDS, Who};
use crate::id::Identifier;
use crate::survival::EffectGrant;
use serde::Deserialize;

/// Gives an effect to all those near who need it, then waits for the `pause` of its behaviour.
/// Effects never add up, nor do those who give them take turns: see `rest`.
#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Bless {
    pub whom: Vec<Who>,
    /// A status effect (`status_effects/`).
    pub effect: Identifier,
    #[serde(default = "one")]
    pub strength: f32,
    pub seconds: f32,
    pub within: f64,
    /// Only to those with less than this share of their health.
    #[serde(default = "one")]
    pub below: f32,
    /// From one gift to the next of this effect to the same one, whoever gives it.
    #[serde(default)]
    pub rest: f32,
}

/// Those it is about, within `within`, go for it and nobody else for a while.
#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Taunt {
    pub whom: Vec<Who>,
    pub within: f64,
    pub seconds: f32,
    /// From one provocation of someone to the next, whoever provokes them.
    #[serde(default)]
    pub rest: f32,
}

/// Brings its owner what lies around, but for what they threw themselves.
#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Fetch {
    /// From itself and from its owner.
    pub range: f64,
    #[serde(default)]
    pub run: bool,
}

fn one() -> f32 {
    1.0
}

fn is_near(within: f64) -> bool {
    (1.0..=MAX_SEARCH).contains(&within)
}

impl Bless {
    pub fn grant(&self) -> EffectGrant {
        EffectGrant {
            effect: self.effect.clone(),
            seconds: self.seconds,
            strength: self.strength,
        }
    }

    pub(super) fn is_right(&self) -> bool {
        is_near(self.within)
            && (0.0..=MAX_SECONDS).contains(&self.seconds)
            && (0.0..=100.0).contains(&self.strength)
            && (0.0..=1.0).contains(&self.below)
            && (0.0..=MAX_SECONDS).contains(&self.rest)
    }
}

impl Taunt {
    pub(super) fn is_right(&self) -> bool {
        is_near(self.within)
            && (0.5..=60.0).contains(&self.seconds)
            && (0.0..=MAX_SECONDS).contains(&self.rest)
    }
}

impl Fetch {
    pub(super) fn is_right(&self) -> bool {
        is_near(self.range)
    }
}
