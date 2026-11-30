//! Sleeping in a bed: allowed at night only, with no danger around; once every player has
//! slept long enough, the night is skipped. The numbers are in `survival.ron` (`sleep`).

use serde::Deserialize;

#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SleepRules {
    /// Sleeping is allowed while the daylight (0 at night, 1 by day) is at most this.
    pub max_daylight: f32,
    /// A hostile creature closer than this (blocks) keeps everyone awake.
    pub danger_radius: f64,
    /// Ticks in bed before the night is skipped.
    pub ticks: u16,
    /// Farthest a bed may be used from, eyes to the block centre.
    pub reach: f64,
}

impl Default for SleepRules {
    fn default() -> Self {
        Self {
            max_daylight: 0.3,
            danger_radius: 8.0,
            ticks: 100,
            reach: 3.0,
        }
    }
}
