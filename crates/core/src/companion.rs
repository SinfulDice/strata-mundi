//! Companions: tamed creatures that go along with their owner (`companion` in
//! `livestock/<name>.ron`), what they are told to do, and the rules they all share
//! (`companions.ron`). What each really does is in its mind (`minds/`).

use crate::id::Identifier;
use crate::pack::{PackError, PackSet, last_file};
use serde::{Deserialize, Serialize};

/// What a companion is for, told to the player.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
pub enum Role {
    Attacker,
    /// Gives a healing effect to its owner.
    Healer,
    /// Draws on itself those who fight its owner.
    Protector,
    /// Fetches what lies around, gives light…
    Helper,
}

impl Role {
    pub const ALL: [Self; 4] = [Self::Attacker, Self::Healer, Self::Protector, Self::Helper];

    /// In translation keys.
    pub fn name(self) -> &'static str {
        match self {
            Self::Attacker => "attacker",
            Self::Healer => "healer",
            Self::Protector => "protector",
            Self::Helper => "helper",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default, Serialize, Deserialize)]
pub enum Order {
    /// Goes along, and fights who fights its owner.
    #[default]
    Follow,
    /// Stays seated where it is.
    Stay,
    /// Goes for one target, then takes its last order again.
    Attack,
    /// Goes along, and for any danger that comes near its owner.
    Defend,
    /// Goes along and keeps away from fights.
    StandBack,
}

impl Order {
    pub const ALL: [Self; 5] = [
        Self::Follow,
        Self::Defend,
        Self::Attack,
        Self::StandBack,
        Self::Stay,
    ];

    /// In translation keys and saves.
    pub fn name(self) -> &'static str {
        match self {
            Self::Follow => "follow",
            Self::Stay => "stay",
            Self::Attack => "attack",
            Self::Defend => "defend",
            Self::StandBack => "stand_back",
        }
    }

    pub fn from_name(name: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|order| order.name() == name)
    }
}

#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(rename = "Companion", deny_unknown_fields)]
pub struct CompanionDef {
    pub role: Role,
    /// The places of what it may wear (`place` in `harnesses/`).
    #[serde(default)]
    pub wears: Vec<Identifier>,
}

/// `companions.ron`. Distances in blocks, times in seconds.
#[derive(Debug, Clone, Copy, PartialEq, Deserialize)]
#[serde(rename = "Companions", deny_unknown_fields)]
pub struct CompanionRules {
    /// How many go along at once; the world may say otherwise.
    pub active: u32,
    /// Farther from its owner than this, one comes back beside them.
    pub lost: f64,
    /// Seconds without any fight before one may come back so.
    pub calm: f32,
    /// None goes after someone farther than this from its owner.
    pub chase: f64,
    /// Those told to defend go for dangers this near their owner.
    pub guard: f64,
    /// Seconds one beaten rests before it comes back.
    pub rest: f32,
}

impl Default for CompanionRules {
    fn default() -> Self {
        Self {
            active: 3,
            lost: 24.0,
            calm: 5.0,
            chase: 24.0,
            guard: 8.0,
            rest: 600.0,
        }
    }
}

/// World option: what becomes of a companion beaten.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
pub enum CompanionDeath {
    /// It slips away, gets better at home and comes back.
    #[default]
    Rest,
    Die,
}

/// The most that may ever go along at once.
pub const MAX_ACTIVE: u32 = 8;

impl CompanionRules {
    fn is_right(&self) -> bool {
        self.active <= MAX_ACTIVE
            && (8.0..=128.0).contains(&self.lost)
            && (0.0..=600.0).contains(&self.calm)
            && (4.0..=64.0).contains(&self.chase)
            && (1.0..=32.0).contains(&self.guard)
            && (0.0..=86_400.0).contains(&self.rest)
    }
}

pub(crate) fn load_companions(packs: &PackSet, errors: &mut Vec<PackError>) -> CompanionRules {
    let Some((rules, path)) = last_file::<CompanionRules>(packs, "companions.ron", errors) else {
        return CompanionRules::default();
    };
    if rules.is_right() {
        return rules;
    }
    let message = "active up to 8, lost from 8 to 128 blocks, calm from 0 to 600 seconds, chase \
                   from 4 to 64 blocks, guard from 1 to 32 blocks, rest from 0 to 86400 seconds";
    errors.push(PackError::invalid(&path, message));
    CompanionRules::default()
}

#[cfg(test)]
#[allow(clippy::unwrap_used)]
mod tests {
    use super::*;

    #[test]
    fn orders_are_read_back_from_their_names() {
        for order in Order::ALL {
            assert_eq!(Order::from_name(order.name()), Some(order));
        }
        assert_eq!(Order::from_name("dance"), None);
    }

    #[test]
    fn rules_out_of_bounds_are_refused() {
        let right = CompanionRules::default();
        assert!(right.is_right());
        let wrong = [
            CompanionRules { active: 9, ..right },
            CompanionRules {
                lost: f64::NAN,
                ..right
            },
            CompanionRules {
                chase: 0.0,
                ..right
            },
            CompanionRules {
                rest: -1.0,
                ..right
            },
        ];
        assert!(wrong.iter().all(|rules| !rules.is_right()));
    }
}
