//! Hanging from a ceiling to sleep.

use super::brick::{MAX_DISTANCE, MAX_SEARCH, Who};
use serde::Deserialize;

/// Hanging from a ceiling at most `range` away, its senses dulled, until someone comes near.
#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Roost {
    /// Those within `within` who keep it awake, or wake it once seen or heard.
    #[serde(default)]
    pub wary: Vec<Who>,
    pub within: f64,
    pub range: f64,
    /// Share of its sight and hearing left.
    pub senses: f64,
}

impl Roost {
    pub(super) fn is_right(&self) -> bool {
        (0.0..=MAX_DISTANCE).contains(&self.within)
            && (1.0..=MAX_SEARCH).contains(&self.range)
            && (0.0..=1.0).contains(&self.senses)
    }
}
