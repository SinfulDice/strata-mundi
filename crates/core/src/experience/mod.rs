//! Experience: points gathered from ores, furnaces and (later) creatures, counted in
//! levels along the pack's curve (`experience.ron`). Levels pay the anvil, and will pay
//! magic (v0.9) through the same `XpCost`.

mod curve;
mod load;

pub use curve::{CurveStep, ExperienceRules};
pub(crate) use load::load_experience;

use serde::{Deserialize, Serialize};

/// What something costs in experience: whole levels (the anvil), or points.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum XpCost {
    Levels(u32),
    Points(u32),
}

/// A body's experience: all the points gathered and not spent. Levels and the bar's
/// progress follow from the curve.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Experience {
    pub points: u32,
}

/// The level reached, the points gathered into the next one, and how many it needs.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct LevelProgress {
    pub level: u32,
    pub into: u32,
    pub needed: u32,
}

impl LevelProgress {
    /// The bar's filling, 0 to 1.
    pub fn fraction(&self) -> f32 {
        if self.needed == 0 {
            return 0.0;
        }
        (f64::from(self.into) / f64::from(self.needed)) as f32
    }
}

impl Experience {
    pub fn progress(&self, rules: &ExperienceRules) -> LevelProgress {
        rules.progress(self.points)
    }

    pub fn level(&self, rules: &ExperienceRules) -> u32 {
        self.progress(rules).level
    }

    /// Adds points, up to the most the curve counts.
    pub fn add_points(&mut self, points: u32, rules: &ExperienceRules) {
        self.points = self.points.saturating_add(points).min(rules.max_points());
    }

    /// Takes points away, down to none.
    pub fn remove_points(&mut self, points: u32) {
        self.points = self.points.saturating_sub(points);
    }

    /// Moves `levels` up or down, keeping the share of the bar already filled.
    pub fn add_levels(&mut self, levels: i64, rules: &ExperienceRules) {
        let now = self.progress(rules);
        let target = (i64::from(now.level) + levels).clamp(0, i64::from(rules.max_level()));
        self.set_level(target as u32, now.fraction(), rules);
    }

    /// Level `level` with `fraction` of the bar towards the next.
    pub fn set_level(&mut self, level: u32, fraction: f32, rules: &ExperienceRules) {
        let level = level.min(rules.max_level());
        let base = rules.points_for_level(level);
        let into = (f64::from(rules.needed(level)) * f64::from(fraction.clamp(0.0, 1.0))) as u32;
        let into = into.min(rules.needed(level).saturating_sub(1));
        self.points = base.saturating_add(into).min(rules.max_points());
    }

    pub fn can_pay(&self, cost: XpCost, rules: &ExperienceRules) -> bool {
        match cost {
            XpCost::Levels(levels) => self.level(rules) >= levels,
            XpCost::Points(points) => self.points >= points,
        }
    }

    /// Pays `cost` if there is enough; `false` and nothing taken otherwise. Paying
    /// levels keeps the share of the bar already filled.
    pub fn pay(&mut self, cost: XpCost, rules: &ExperienceRules) -> bool {
        if !self.can_pay(cost, rules) {
            return false;
        }
        match cost {
            XpCost::Levels(levels) => self.add_levels(-i64::from(levels), rules),
            XpCost::Points(points) => self.remove_points(points),
        }
        true
    }

    /// Points left on the ground at death (milestone 10): some per level, capped.
    pub fn death_drop(&self, rules: &ExperienceRules) -> u32 {
        let per_level = self.level(rules).saturating_mul(rules.death.per_level);
        per_level.min(rules.death.max).min(self.points)
    }
}

/// Whole points from a fractional amount: the fraction counts as a chance (`roll` from
/// 0 to 1), so 0.7 per cooking gives 7 points over 10 cookings on average.
pub fn whole_points(amount: f32, roll: f32) -> u32 {
    if !amount.is_finite() || amount <= 0.0 {
        return 0;
    }
    let whole = amount.floor();
    let extra = u32::from(roll < amount - whole);
    (whole.min(u32::MAX as f32) as u32).saturating_add(extra)
}

#[cfg(test)]
#[allow(clippy::unwrap_used)]
mod tests;
