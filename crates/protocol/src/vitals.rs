//! The survival gauges as the HUD shows them, and the harm the player takes.

use serde::{Deserialize, Serialize};
use strata_core::content::ItemId;
use strata_core::id::Identifier;
use strata_core::survival::temperature::TemperatureZone;

/// Health, needs and effects of the player, sent when they change.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct VitalsView {
    pub health: f32,
    pub max_health: f32,
    /// `None` when the world turns hunger off (the bar is hidden).
    pub food: Option<f32>,
    pub max_food: f32,
    pub saturation: f32,
    pub thirst: Option<f32>,
    pub max_thirst: f32,
    pub stamina: Option<f32>,
    pub max_stamina: f32,
    /// Ticks of breath left and at most: shown only under water or while it refills.
    pub breath: u16,
    pub max_breath: u16,
    /// Sprinting allowed (the client's prediction walks otherwise).
    pub can_sprint: bool,
    pub effects: Vec<EffectView>,
    /// The item being eaten, drunk or applied, and the ticks left of this use.
    pub using: Option<(ItemId, u16)>,
    /// `None` when the world turns temperature off.
    pub temperature: Option<TemperatureView>,
    /// Share of the walking speed kept (heavy armour, the cold), for the prediction.
    pub speed: f32,
    /// Nothing moves the body but what pushes it, for the prediction.
    pub held: bool,
    /// It can neither strike, nor use its hands.
    pub barred: (bool, bool),
    pub experience: ExperienceView,
    /// Health left to the creature they ride, 0 to 1.
    pub mount: Option<f32>,
}

/// The experience bar: level, the bar's filling (0 to 1) and all the points.
#[derive(Debug, Clone, Copy, Default, PartialEq, Serialize, Deserialize)]
pub struct ExperienceView {
    pub level: u32,
    pub progress: f32,
    pub points: u32,
}

/// The felt temperature (in steps of half a degree) and its zone.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct TemperatureView {
    pub felt: f32,
    pub zone: TemperatureZone,
    /// Still wet from the water.
    pub wet: bool,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct EffectView {
    pub effect: Identifier,
    /// `None` for a curse, which waits for its remedy.
    pub seconds_left: Option<u32>,
    pub harmful: bool,
}

/// The player was hurt: the screen flashes and shakes (when the kind does), a sound plays.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct HurtView {
    pub kind: Identifier,
    pub amount: f32,
    pub shakes: bool,
}

/// How a creature takes one kind of harm.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum Answer {
    #[default]
    Ordinary,
    /// It hurts more than others.
    Weak,
    Resists,
}

/// A blow the player landed on an entity (a training dummy tells the damage).
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct StrikeView {
    pub target: crate::NetEntity,
    pub amount: f32,
    pub critical: bool,
    pub answer: Answer,
    /// Damage the target took since it was last whole.
    pub total: f32,
}
