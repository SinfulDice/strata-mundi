//! The statistics screen: the general ones in the packs' order, then blocks mined and
//! placed, then items crafted, each with its value written in its unit.

use super::menu::{Effect, Shared};
use crate::ui::{OptionRow, ScreenModel};
use strata_core::content::Content;
use strata_core::id::Identifier;
use strata_core::stats::{StatPer, StatUnit, Statistics};
use strata_core::survival::engine;

/// Rows shown at once (statistics.ron).
const VISIBLE_ROWS: usize = 11;
const TABS: [&str; 3] = [
    "ui-statistics-general",
    "ui-statistics-blocks",
    "ui-statistics-items",
];

#[derive(Debug, Default)]
pub struct StatisticsState {
    pub tab: usize,
    pub scroll: usize,
}

pub struct StatisticsModel<'a> {
    pub state: &'a mut StatisticsState,
    pub stats: Option<&'a Statistics>,
    pub shared: Shared<'a>,
}

impl StatisticsModel<'_> {
    fn rows(&self) -> Vec<OptionRow> {
        let Some(stats) = self.stats else {
            return Vec::new();
        };
        let content = self.shared.content;
        match self.state.tab {
            0 => (content.statistics.general())
                .map(|(id, def)| self.row(id, value_text(&self.shared, def.unit, stats.get(id))))
                .collect(),
            1 => self.block_rows(stats),
            _ => self.per_rows(stats, StatPer::Item),
        }
    }

    fn row(&self, id: &Identifier, value: String) -> OptionRow {
        OptionRow {
            label: self.shared.tr(&id.translation_key("stat")),
            value,
            ..OptionRow::default()
        }
    }

    /// One row per block: mined and placed together.
    fn block_rows(&self, stats: &Statistics) -> Vec<OptionRow> {
        let (mined, placed) = (engine("mined"), engine("placed"));
        let mut blocks: Vec<&Identifier> = [&mined, &placed]
            .iter()
            .filter_map(|stat| stats.per_kind.get(*stat))
            .flat_map(|counts| counts.keys())
            .collect();
        blocks.sort();
        blocks.dedup();
        let language = &self.shared.settings.interface.language;
        blocks
            .into_iter()
            .map(|block| OptionRow {
                label: self
                    .shared
                    .content
                    .translations
                    .text(language, &block.translation_key("block")),
                value: self.shared.tr_with(
                    "stat-value-mined-placed",
                    &[
                        ("mined", stats.get_for(&mined, block).to_string()),
                        ("placed", stats.get_for(&placed, block).to_string()),
                    ],
                ),
                ..OptionRow::default()
            })
            .collect()
    }

    /// Every statistic counted per item, one row per item and statistic.
    fn per_rows(&self, stats: &Statistics, per: StatPer) -> Vec<OptionRow> {
        let content: &Content = self.shared.content;
        let language = &self.shared.settings.interface.language;
        content
            .statistics
            .per(per)
            .flat_map(|(stat, _)| {
                let counts = stats.per_kind.get(stat).into_iter().flatten();
                counts.map(move |(item, count)| (stat, item, *count))
            })
            .map(|(stat, item, count)| {
                let name = content
                    .items
                    .key(item)
                    .map_or_else(|| item.to_string(), |id| content.item_name(id, language));
                let stat = self.shared.tr(&stat.translation_key("stat"));
                OptionRow {
                    label: self
                        .shared
                        .tr_with("stat-per-item", &[("item", name), ("stat", stat)]),
                    value: count.to_string(),
                    ..OptionRow::default()
                }
            })
            .collect()
    }
}

/// A value in its unit: blocks or km, hours and minutes, hearts.
pub fn value_text(shared: &Shared<'_>, unit: StatUnit, value: u64) -> String {
    match unit {
        StatUnit::Count => value.to_string(),
        StatUnit::Distance if value >= 100_000 => shared.tr_with(
            "stat-value-km",
            &[("value", format!("{:.2}", value as f64 / 100_000.0))],
        ),
        StatUnit::Distance => {
            shared.tr_with("stat-value-blocks", &[("value", (value / 100).to_string())])
        }
        StatUnit::Time => {
            let minutes = value / 20 / 60;
            let args = [
                ("hours", (minutes / 60).to_string()),
                ("minutes", (minutes % 60).to_string()),
            ];
            shared.tr_with("stat-value-time", &args)
        }
        StatUnit::Health => shared.tr_with(
            "stat-value-hearts",
            &[("value", format!("{:.1}", value as f64 / 20.0))],
        ),
    }
}

impl ScreenModel for StatisticsModel<'_> {
    fn text(&self, id: &str) -> Option<String> {
        match id {
            "empty" if self.rows().is_empty() => Some(self.shared.tr("ui-statistics-empty")),
            "empty" => Some(String::new()),
            _ => None,
        }
    }

    fn tabs(&self, _: &str) -> Vec<String> {
        TABS.iter().map(|key| self.shared.tr(key)).collect()
    }

    fn selected(&self, id: &str) -> Option<usize> {
        (id == "tabs").then_some(self.state.tab)
    }

    fn option_rows(&self, _: &str) -> Vec<OptionRow> {
        let rows = self.rows();
        rows.into_iter()
            .skip(self.state.scroll)
            .take(VISIBLE_ROWS)
            .collect()
    }

    fn scroll(&mut self, _: &str, rows: i32) {
        let max = self.rows().len().saturating_sub(VISIBLE_ROWS) as i32;
        self.state.scroll = (self.state.scroll as i32 + rows).clamp(0, max.max(0)) as usize;
    }

    fn activate(&mut self, id: &str, index: usize) {
        match id {
            "tabs" => {
                *self.state = StatisticsState {
                    tab: index.min(TABS.len() - 1),
                    scroll: 0,
                }
            }
            "back" => self.shared.effects.push(Effect::Pop),
            _ => {}
        }
    }
}
