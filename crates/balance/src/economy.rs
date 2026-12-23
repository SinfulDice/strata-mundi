//! The costs of every item for a player with given tools.

use crate::cost::{Costs, Economy};
use crate::gather::Source;
use crate::gear::Stage;
use crate::mining::World;
use crate::process::{self, Kind, Process};
use std::collections::BTreeMap;
use strata_core::content::{ItemId, TICKS_PER_SECOND};

/// Costs and where the raw materials come from.
pub struct Ledger {
    pub costs: Costs,
    pub sources: BTreeMap<ItemId, Source>,
}

impl World<'_> {
    /// What items cost with `tools` in the bag, by the processes `allowed`.
    pub fn ledger(
        &self,
        tools: &[ItemId],
        allowed: impl Fn(&Process) -> bool,
    ) -> anyhow::Result<Ledger> {
        self.settle(self.sources(tools), allowed)
    }

    /// Costs for reference: stone tools, and better ones only for what stone cannot get.
    pub fn reference(&self, stages: &[Stage]) -> anyhow::Result<Ledger> {
        let stone = stages.iter().filter(|stage| stage.level <= 1);
        let tools: Vec<ItemId> = stone.flat_map(|stage| stage.tools.clone()).collect();
        let mut sources = self.sources(&tools);
        let all = self.game.content.items.iter();
        let every: Vec<ItemId> = all
            .filter(|(_, _, item)| item.tool.is_some())
            .map(|(id, _, _)| id)
            .collect();
        for (item, source) in self.sources(&every) {
            sources.entry(item).or_insert(source);
        }
        self.settle(sources, |_| true)
    }

    fn settle(
        &self,
        sources: BTreeMap<ItemId, Source>,
        allowed: impl Fn(&Process) -> bool,
    ) -> anyhow::Result<Ledger> {
        let content = &self.game.content;
        let mut processes = process::all(self.game, self.player);
        processes.retain(allowed);
        let seconds = |ticks: u32| f64::from(ticks) / f64::from(TICKS_PER_SECOND);
        // Charcoal burns to make charcoal: a fuel that must be cooked first is left out,
        // or its cost would go round in circles.
        let cooked = |item: ItemId| {
            let made = |p: &Process| p.kind == Kind::Cook && p.result == item;
            !sources.contains_key(&item) && processes.iter().any(made)
        };
        let fuels: BTreeMap<ItemId, f64> = (content.cooking.fuels())
            .filter(|(item, _)| !cooked(*item))
            .map(|(item, ticks)| (item, seconds(ticks)))
            .collect();
        let costs = Costs::new(Economy {
            processes,
            gathered: (sources.iter()).map(|(&i, s)| (i, s.seconds())).collect(),
            fuels,
            remainders: (content.items.iter())
                .filter_map(|(item, _, entry)| Some((item, entry.remainder?)))
                .collect(),
            furnace_wait: self.player.furnace_wait,
        })?;
        Ok(Ledger { costs, sources })
    }
}
