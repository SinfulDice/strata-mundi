//! World options of knowledge: what is learnt by playing and what is known from the
//! start. Recipes have their own older option (`discover_recipes`); in creative
//! everything is known whatever these say.

use serde::{Deserialize, Serialize};

/// Each field: `true` when it is discovered by playing, `false` when all is known.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct Discovery {
    /// Item statistics (damage, protection, slots): see `Discovery::stats_known`.
    #[serde(default = "yes")]
    pub stats: bool,
    /// Spells (v0.9).
    #[serde(default = "yes")]
    pub spells: bool,
    /// Creatures, their weaknesses and loot (v0.4).
    #[serde(default = "yes")]
    pub bestiary: bool,
    /// Texts of the world's history.
    #[serde(default = "yes")]
    pub lore: bool,
}

fn yes() -> bool {
    true
}

impl Default for Discovery {
    fn default() -> Self {
        Self {
            stats: true,
            spells: true,
            bestiary: true,
            lore: true,
        }
    }
}

impl Discovery {
    /// Nothing left to discover (creative).
    pub const ALL_KNOWN: Self = Self {
        stats: false,
        spells: false,
        bestiary: false,
        lore: false,
    };

    /// Whether the statistics of an item may be shown: the knowledge of milestone 13
    /// answers here once items can be studied; until then a world discovering them
    /// still shows them.
    pub fn stats_known(&self, studied: impl FnOnce() -> bool) -> bool {
        !self.stats || studied()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn known_stats_skip_the_study() {
        assert!(Discovery::ALL_KNOWN.stats_known(|| false));
        assert!(!Discovery::default().stats_known(|| false));
        assert!(Discovery::default().stats_known(|| true));
    }
}
