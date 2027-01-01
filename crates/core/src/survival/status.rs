//! `status_effects/<name>.ron`: what lasts on a body for a while, good or bad, and the
//! curses, which last until they are lifted.

use crate::id::Identifier;
use serde::Deserialize;

/// One effect never adds up with itself (`StatusEffects`): the strongest is in force.
#[derive(Debug, Clone, Default, PartialEq, Deserialize)]
#[serde(rename = "StatusEffect", default, deny_unknown_fields)]
pub struct StatusEffectDef {
    /// Shown in red, cured by care items that name it, without hold on a creative player.
    pub harmful: bool,
    /// Health given every `every` ticks, times the strength.
    pub heal: Option<Periodic>,
    /// Damage of `kind` dealt every `every` ticks, times the strength.
    pub damage: Option<PeriodicDamage>,
    /// Ends in water (burning).
    pub ends_in_water: bool,
    /// Stats it gives while it lasts (`item_stats/`, times the strength): of the effects
    /// and the equipment giving one stat, the strongest counts (a resistance potion gives
    /// `strata:fire_resistance`).
    pub stats: Vec<(Identifier, f32)>,
    /// Share of the walking speed kept or gained at strength 1.
    pub speed: Option<f32>,
    /// Share of the health given back by food and care.
    pub healing: Option<f32>,
    /// Share of the distance from which creatures notice it.
    pub noticed: Option<f32>,
    /// Points of harm it takes instead of the body, times the strength; then it is over.
    pub shield: Option<f32>,
    /// What the body cannot do meanwhile.
    pub bars: Vec<Act>,
    /// A creature runs away from who did this.
    pub flees: bool,
    /// Losing health ends it (sleep).
    pub ends_when_hurt: bool,
    /// Takes the body over: short on a player, and never twice in a row (`ControlRules`).
    pub control: bool,
    /// No `control` effect takes hold.
    pub steadies: bool,
    /// Effects it ends when it takes hold (fire melts frost).
    pub ousts: Vec<Identifier>,
    /// It lasts until one of these is done, whatever its seconds.
    pub curse: Option<Vec<Remedy>>,
    /// Drawn around a creature that bears it (`particles/`).
    pub sign: Option<Identifier>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
pub enum Act {
    /// Walk, jump, swim.
    Move,
    /// Give a blow.
    Strike,
    /// Break, place, use what is in hand.
    Use,
}

/// What lifts a curse; an item does it by naming the curse in its `cures`.
#[derive(Debug, Clone, Copy, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub enum Remedy {
    /// A night slept to the morning.
    Night,
    /// Seconds in a row where a source of heat adds at least so many degrees.
    Warmth { seconds: f32, degrees: f32 },
    /// Seconds in a row in water.
    Bath(f32),
}

/// `control` in `survival.ron`.
#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct ControlRules {
    /// Seconds a control effect lasts on a player, at most.
    pub longest: f32,
    /// What the body then has, and for how many seconds once it is free again.
    pub steadied: Option<(Identifier, f32)>,
}

impl Default for ControlRules {
    fn default() -> Self {
        Self {
            longest: 3.0,
            steadied: None,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Periodic {
    pub amount: f32,
    pub every: u16,
}

#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct PeriodicDamage {
    pub kind: Identifier,
    pub amount: f32,
    pub every: u16,
    /// Health it never goes below (poison does not kill).
    #[serde(default)]
    pub leaves: f32,
}

/// An effect given by an item, a block or a companion.
#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct EffectGrant {
    pub effect: Identifier,
    pub seconds: f32,
    #[serde(default = "one")]
    pub strength: f32,
}

/// An effect a blow may leave.
#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(rename = "Inflict", deny_unknown_fields)]
pub struct Inflict {
    pub effect: Identifier,
    /// Nothing for a curse.
    #[serde(default)]
    pub seconds: f32,
    #[serde(default = "one")]
    pub strength: f32,
    /// In percent, for each blow that hurts.
    #[serde(default = "always")]
    pub chance: f32,
}

impl Inflict {
    pub const LONGEST: f32 = 3600.0;

    pub fn is_right(&self) -> bool {
        (0.0..=Self::LONGEST).contains(&self.seconds)
            && (0.0..=100.0).contains(&self.strength)
            && (0.0..=100.0).contains(&self.chance)
    }

    pub fn grant(&self) -> EffectGrant {
        EffectGrant {
            effect: self.effect.clone(),
            seconds: self.seconds,
            strength: self.strength,
        }
    }
}

fn one() -> f32 {
    1.0
}

fn always() -> f32 {
    100.0
}

impl StatusEffectDef {
    pub fn is_curse(&self) -> bool {
        self.curse.is_some()
    }

    /// Who bears it can be told by looking at it.
    pub(super) fn shows(&self) -> bool {
        self.sign.is_some() || self.hides()
    }

    /// Who bears it is not drawn.
    pub fn hides(&self) -> bool {
        self.noticed.is_some_and(|share| share < 1.0)
    }

    /// `share` (at strength 1) at this strength: half as strong, half as far from 1.
    fn scaled(share: Option<f32>, strength: f32) -> Option<f32> {
        share.map(|share| (1.0 + (share - 1.0) * strength).clamp(0.0, 4.0))
    }

    pub(super) fn speed_at(&self, strength: f32) -> Option<f32> {
        Self::scaled(self.speed, strength)
    }

    pub(super) fn healing_at(&self, strength: f32) -> Option<f32> {
        Self::scaled(self.healing, strength)
    }

    pub(super) fn noticed_at(&self, strength: f32) -> Option<f32> {
        Self::scaled(self.noticed, strength)
    }
}

/// `weapon_effects/<name>.ron`: what the blows given with some items leave.
#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(rename = "WeaponEffects", deny_unknown_fields)]
pub struct WeaponEffectsDef {
    pub items: Vec<Identifier>,
    pub inflicts: Vec<Inflict>,
}
