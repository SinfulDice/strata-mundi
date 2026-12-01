//! Dying: what becomes of the belongings (world option) and the message telling how.
//! Each kind of damage has its own messages (`death_messages` variants in its file),
//! the others share the generic ones (`survival.ron`).

use super::Survival;
use crate::id::Identifier;
use serde::{Deserialize, Serialize};

/// World option: what becomes of a player's belongings when they die.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum DeathItems {
    /// Everything falls to the ground around the body, experience as orbs.
    #[default]
    Drop,
    /// Everything goes into a gravestone only its owner may open.
    Tomb,
    /// Nothing is lost.
    Keep,
}

impl DeathItems {
    pub const ALL: [Self; 3] = [Self::Drop, Self::Tomb, Self::Keep];

    pub fn name(self) -> &'static str {
        match self {
            Self::Drop => "drop",
            Self::Tomb => "tomb",
            Self::Keep => "keep",
        }
    }

    pub fn from_name(name: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|mode| mode.name() == name)
    }
}

/// World option: what becomes of the belongings of a player dying in another dimension
/// than Terra (stored now, used once other dimensions exist).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum AwayDeath {
    /// Everything stays where the body fell.
    #[default]
    Drop,
    /// Everything goes into a gravestone.
    Tomb,
}

impl AwayDeath {
    pub const ALL: [Self; 2] = [Self::Drop, Self::Tomb];

    pub fn name(self) -> &'static str {
        match self {
            Self::Drop => "drop",
            Self::Tomb => "tomb",
        }
    }

    pub fn from_name(name: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|mode| mode.name() == name)
    }
}

/// The translation key of message `variant` (from 1) for `cause`, generic when `None`.
pub fn death_message_key(cause: Option<&Identifier>, variant: u8) -> String {
    match cause {
        Some(cause) => format!("{}-{variant}", cause.translation_key("death")),
        None => format!("death-generic-{variant}"),
    }
}

impl Survival {
    /// The cause whose messages tell a death by `kind` (`None`: the generic ones), and how
    /// many variants it has.
    pub fn death_messages(&self, kind: Option<&Identifier>) -> (Option<Identifier>, u8) {
        let own = kind.and_then(|kind| {
            let count = self.damage.get(kind)?.death_messages;
            (count > 0).then(|| (kind.clone(), count))
        });
        match own {
            Some((kind, count)) => (Some(kind), count),
            None => (None, self.rules.death_messages.max(1)),
        }
    }

    /// Every death message key the packs may ask for.
    pub fn death_message_keys(&self) -> Vec<String> {
        let generic = (1..=self.rules.death_messages.max(1)).map(|n| death_message_key(None, n));
        let own = self.damage.iter().flat_map(|(kind, def)| {
            (1..=def.death_messages).map(move |n| death_message_key(Some(kind), n))
        });
        generic.chain(own).collect()
    }
}
