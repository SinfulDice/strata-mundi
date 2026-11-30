//! `experience.ron`: the level curve, how gathered points split into orbs, what death
//! leaves. The last pack that has the file wins; without one, Minecraft's values apply.

use serde::Deserialize;

/// From level `from` on (until the next step), going from level `L` to `L + 1` takes
/// `base + per_level × L` points (at least one).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct CurveStep {
    pub from: u32,
    pub base: i64,
    pub per_level: i64,
}

/// Points left on the ground at death: `per_level` per level, at most `max`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct DeathDrop {
    pub per_level: u32,
    pub max: u32,
}

#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(rename = "Experience", deny_unknown_fields)]
pub struct ExperienceRules {
    /// Sorted by `from`, the first from level 0.
    pub curve: Vec<CurveStep>,
    pub max_level: u32,
    /// Values an orb may hold: points given out are split into the biggest that fit.
    pub orb_values: Vec<u32>,
    /// Most orbs one gift makes (the last one takes what is left).
    pub orbs_per_gift: u32,
    pub death: DeathDrop,
}

impl Default for ExperienceRules {
    fn default() -> Self {
        Self {
            curve: vec![
                CurveStep {
                    from: 0,
                    base: 7,
                    per_level: 2,
                },
                CurveStep {
                    from: 16,
                    base: -38,
                    per_level: 5,
                },
                CurveStep {
                    from: 31,
                    base: -158,
                    per_level: 9,
                },
            ],
            max_level: 10_000,
            orb_values: vec![1, 3, 7, 17, 37, 73, 149, 307, 617, 1237, 2477],
            orbs_per_gift: 16,
            death: DeathDrop {
                per_level: 7,
                max: 100,
            },
        }
    }
}

impl ExperienceRules {
    /// Sorted, starting at level 0, values above zero, totals within `u32`.
    pub(super) fn clamped(mut self) -> Self {
        self.curve.sort_by_key(|step| step.from);
        self.curve.dedup_by_key(|step| step.from);
        if self.curve.first().is_none_or(|step| step.from != 0) {
            self.curve.insert(
                0,
                CurveStep {
                    from: 0,
                    base: 1,
                    per_level: 0,
                },
            );
        }
        self.orb_values.retain(|&value| value > 0);
        self.orb_values.sort_unstable();
        self.orb_values.dedup();
        if self.orb_values.first() != Some(&1) {
            self.orb_values.insert(0, 1);
        }
        self.orbs_per_gift = self.orbs_per_gift.clamp(1, 256);
        self.max_level = self.max_level.max(1);
        while self.max_level > 1 && self.total_u64(self.max_level) > u64::from(u32::MAX) {
            self.max_level /= 2;
        }
        self
    }

    pub fn max_level(&self) -> u32 {
        self.max_level
    }

    /// Points from level `level` to the next.
    pub fn needed(&self, level: u32) -> u32 {
        let step = self
            .curve
            .iter()
            .rev()
            .find(|step| step.from <= level)
            .copied()
            .unwrap_or(CurveStep {
                from: 0,
                base: 1,
                per_level: 0,
            });
        let points = step.base + step.per_level * i64::from(level);
        points.clamp(1, i64::from(u32::MAX)) as u32
    }

    /// Points it takes to reach `level` from nothing.
    pub fn points_for_level(&self, level: u32) -> u32 {
        self.total_u64(level.min(self.max_level))
            .min(u64::from(u32::MAX)) as u32
    }

    /// The most points that count: the top of the last level.
    pub fn max_points(&self) -> u32 {
        self.points_for_level(self.max_level)
    }

    /// Sum of `needed` below `level`, a segment of the curve at a time.
    fn total_u64(&self, level: u32) -> u64 {
        let mut total: u64 = 0;
        for (index, step) in self.curve.iter().enumerate() {
            let end = self
                .curve
                .get(index + 1)
                .map_or(level, |next| next.from.min(level));
            if step.from >= end {
                continue;
            }
            total = total.saturating_add(self.segment_sum(*step, end));
        }
        total
    }

    /// Sum of `needed` from `step.from` to `end` (excluded): an arithmetic series when
    /// every term is above the floor of one point (a line has its extremes at its ends).
    fn segment_sum(&self, step: CurveStep, end: u32) -> u64 {
        let term = |l: u32| i128::from(step.base) + i128::from(step.per_level) * i128::from(l);
        let (first, last) = (term(step.from), term(end - 1));
        if first < 1 || last < 1 {
            return (step.from..end).map(|l| u64::from(self.needed(l))).sum();
        }
        let count = i128::from(end - step.from);
        let sum = (first + last) * count / 2;
        u64::try_from(sum).unwrap_or(u64::MAX)
    }

    /// The level `points` reach, and how far into the next.
    pub fn progress(&self, points: u32) -> super::LevelProgress {
        let (mut low, mut high) = (0, self.max_level);
        while low < high {
            let middle = low + (high - low).div_ceil(2);
            if self.points_for_level(middle) <= points {
                low = middle;
            } else {
                high = middle - 1;
            }
        }
        super::LevelProgress {
            level: low,
            into: points.saturating_sub(self.points_for_level(low)),
            needed: self.needed(low),
        }
    }

    /// `points` as orb values, biggest first, at most `orbs_per_gift` of them.
    pub fn split_orbs(&self, points: u32) -> Vec<u32> {
        let mut orbs = Vec::new();
        let mut left = points;
        while left > 0 {
            if orbs.len() + 1 >= self.orbs_per_gift as usize {
                orbs.push(left);
                break;
            }
            let value = self
                .orb_values
                .iter()
                .rev()
                .find(|&&value| value <= left)
                .copied()
                .unwrap_or(left);
            orbs.push(value);
            left -= value;
        }
        orbs
    }
}
