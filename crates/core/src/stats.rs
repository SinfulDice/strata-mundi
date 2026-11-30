//! Statistics, as in Minecraft: what a player has done, counted by the server and saved
//! with them. The packs list the statistics shown (`statistics/<name>.ron`: unit, per
//! block or item, order); the engine counts its own (`strata:jumps`…), packs may add more
//! for mods.

use crate::id::Identifier;
use crate::pack::{PackError, PackSet, Sourced};
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

/// How a value is counted and written.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Deserialize)]
pub enum StatUnit {
    #[default]
    Count,
    /// Centimetres, written in blocks or kilometres.
    Distance,
    /// Ticks, written in hours and minutes.
    Time,
    /// Tenths of a health point, written in hearts.
    Health,
}

/// A statistic counted for each kind of thing (blocks mined, items crafted).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
pub enum StatPer {
    Block,
    Item,
}

/// `statistics/<name>.ron`.
#[derive(Debug, Clone, Copy, PartialEq, Deserialize)]
#[serde(rename = "Statistic", deny_unknown_fields)]
pub struct StatisticDef {
    #[serde(default)]
    pub unit: StatUnit,
    #[serde(default)]
    pub per: Option<StatPer>,
    /// Smaller first on the screen.
    #[serde(default)]
    pub order: i32,
}

/// The statistics of the packs, in their order.
#[derive(Debug, Clone, Default)]
pub struct StatisticDefs {
    pub list: Vec<(Identifier, StatisticDef)>,
}

impl StatisticDefs {
    pub fn load(packs: &PackSet, errors: &mut Vec<PackError>) -> Self {
        let mut list: Vec<(Identifier, StatisticDef)> = packs
            .layered::<StatisticDef>("statistics", errors)
            .into_iter()
            .map(|(id, Sourced { value, .. })| (id, value))
            .collect();
        list.sort_by(|a, b| (a.1.order, &a.0).cmp(&(b.1.order, &b.0)));
        Self { list }
    }

    /// The general ones (not per block or item).
    pub fn general(&self) -> impl Iterator<Item = &(Identifier, StatisticDef)> {
        self.list.iter().filter(|(_, def)| def.per.is_none())
    }

    pub fn per(&self, per: StatPer) -> impl Iterator<Item = &(Identifier, StatisticDef)> {
        self.list
            .iter()
            .filter(move |(_, def)| def.per == Some(per))
    }
}

/// One player's statistics.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct Statistics {
    #[serde(default)]
    pub general: BTreeMap<Identifier, u64>,
    /// By statistic, then by block or item.
    #[serde(default)]
    pub per_kind: BTreeMap<Identifier, BTreeMap<Identifier, u64>>,
}

impl Statistics {
    pub fn add(&mut self, stat: &Identifier, amount: u64) {
        if amount > 0 {
            let value = self.general.entry(stat.clone()).or_default();
            *value = value.saturating_add(amount);
        }
    }

    pub fn add_for(&mut self, stat: &Identifier, kind: &Identifier, amount: u64) {
        if amount > 0 {
            let counts = self.per_kind.entry(stat.clone()).or_default();
            let value = counts.entry(kind.clone()).or_default();
            *value = value.saturating_add(amount);
        }
    }

    pub fn get(&self, stat: &Identifier) -> u64 {
        self.general.get(stat).copied().unwrap_or(0)
    }

    pub fn get_for(&self, stat: &Identifier, kind: &Identifier) -> u64 {
        (self.per_kind.get(stat))
            .and_then(|counts| counts.get(kind))
            .copied()
            .unwrap_or(0)
    }
}

/// Distances are counted in centimetres.
pub fn centimetres(blocks: f64) -> u64 {
    if blocks.is_finite() && blocks > 0.0 {
        (blocks * 100.0).round() as u64
    } else {
        0
    }
}

/// Health is counted in tenths of a point.
pub fn health_tenths(points: f32) -> u64 {
    if points.is_finite() && points > 0.0 {
        (points * 10.0).round() as u64
    } else {
        0
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn id(text: &str) -> Identifier {
        text.parse()
            .unwrap_or_else(|_| Identifier::builtin("strata", "x"))
    }

    #[test]
    fn counters_add_up_and_never_overflow() {
        let mut stats = Statistics::default();
        let jumps = id("strata:jumps");
        stats.add(&jumps, 2);
        stats.add(&jumps, 3);
        stats.add(&jumps, 0);
        assert_eq!(stats.get(&jumps), 5);
        assert!(!stats.general.contains_key(&id("strata:deaths")));
        stats.add(&jumps, u64::MAX);
        assert_eq!(stats.get(&jumps), u64::MAX);
        let mined = id("strata:mined");
        stats.add_for(&mined, &id("strata:stone"), 4);
        stats.add_for(&mined, &id("strata:stone"), 1);
        assert_eq!(stats.get_for(&mined, &id("strata:stone")), 5);
        assert_eq!(stats.get_for(&mined, &id("strata:dirt")), 0);
        assert_eq!(centimetres(1.234), 123);
        assert_eq!(centimetres(f64::NAN), 0);
        assert_eq!(health_tenths(2.55), 26);
    }
}
