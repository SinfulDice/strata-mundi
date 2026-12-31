//! What a species minds on its way (`path` in the `mob` of `entities/<name>.ron`).

use serde::Deserialize;

/// What it climbs, besides stairs and single blocks.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Deserialize)]
pub enum Climbs {
    #[default]
    Nothing,
    /// Ladders and ropes.
    Ladders,
    /// Any wall, and ladders too.
    Walls,
}

/// How it breaks down a door shut before who it hunts, in the worlds that let it.
#[derive(Debug, Clone, Copy, PartialEq, Deserialize)]
#[serde(rename = "Batters", deny_unknown_fields)]
pub struct Batters {
    /// Seconds a door holds, however many strike it.
    pub seconds: f32,
    /// What a door counts for on its way: it goes around for less.
    pub cost: f32,
}

/// Costs are in blocks: a path goes around what costs more than the detour.
#[derive(Debug, Clone, Copy, PartialEq, Deserialize)]
#[serde(rename = "Path", default, deny_unknown_fields)]
pub struct PathDef {
    /// What a block through a liquid counts for, 1 being dry ground.
    pub water: f32,
    /// Goes where it has to swim, or to walk with its head under water.
    pub deep_water: bool,
    /// Added next to what hurts (lava, fire); it never goes through.
    pub danger: f32,
    /// Added to each jump.
    pub jump: f32,
    /// Highest drop it takes, in blocks. Into water, any.
    pub fall: f32,
    /// Opens doors and gates, each for this much; they stop the others.
    pub doors: Option<f32>,
    pub batters: Option<Batters>,
    pub climbs: Climbs,
}

impl Default for PathDef {
    fn default() -> Self {
        Self {
            water: 3.0,
            deep_water: true,
            danger: 8.0,
            jump: 0.5,
            fall: 3.0,
            doors: None,
            batters: None,
            climbs: Climbs::Nothing,
        }
    }
}

impl PathDef {
    pub(super) fn is_right(&self) -> bool {
        let cost = |value: f32| (0.0..=100.0).contains(&value);
        let holds = |batters: Batters| (1.0..=600.0).contains(&batters.seconds);
        (1.0..=100.0).contains(&self.water)
            && self.batters.is_none_or(holds)
            && (0.0..=64.0).contains(&self.fall)
            && [
                self.danger,
                self.jump,
                self.doors.unwrap_or(0.0),
                self.batters.map_or(0.0, |batters| batters.cost),
            ]
            .into_iter()
            .all(cost)
    }
}
