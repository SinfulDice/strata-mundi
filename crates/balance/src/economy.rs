//! The costs of every item for a player with given tools.

use crate::cost::{Bill, Costs, Economy};
use crate::gather::Source;
use crate::gear::Stage;
use crate::mining::{Ore, World};
use crate::process::{Kind, Process};
use anyhow::bail;
use std::collections::BTreeMap;
use strata_core::content::{ItemId, TICKS_PER_SECOND};

/// Tools cost ores, and ores wear tools: prices are worked out again until they hold.
const MAX_ROUNDS: usize = 40;
const SETTLED: f64 = 1e-3;

/// Costs, where the raw materials come from and what the tools are worth.
pub struct Ledger {
    pub costs: Costs,
    pub sources: BTreeMap<ItemId, Source>,
    pub prices: Prices,
}

/// Seconds and materials of the tools worn out.
#[derive(Debug, Clone, Default)]
pub struct Prices(BTreeMap<ItemId, (f64, Bill)>);

impl Prices {
    fn of(tools: &[ItemId], costs: &Costs) -> Self {
        let priced = tools.iter().filter_map(|&tool| {
            let bill = costs.bill(tool)?.clone();
            Some((tool, (costs.seconds(tool)?, bill)))
        });
        Self(priced.collect())
    }

    /// Seconds each use of `tool` costs.
    pub fn per_use(&self, world: &World<'_>, tool: ItemId) -> f64 {
        let seconds = self.0.get(&tool).map_or(0.0, |(seconds, _)| *seconds);
        seconds / world.durability(tool)
    }

    /// Blocks of `ore` each use of `tool` costs.
    pub fn spent(&self, world: &World<'_>, tool: ItemId, ore: &Ore) -> f64 {
        let raws = self
            .0
            .get(&tool)
            .into_iter()
            .flat_map(|(_, bill)| &bill.raws);
        let count: f64 = raws
            .filter(|&(&raw, _)| {
                world
                    .ore_of(raw)
                    .is_some_and(|i| world.ores[i].blocks == ore.blocks)
            })
            .map(|(_, count)| count)
            .sum();
        count / world.durability(tool)
    }

    fn settled(&self, before: &Self) -> bool {
        self.0.len() == before.0.len()
            && self.0.iter().all(|(tool, (seconds, _))| {
                let known = before.0.get(tool).map_or(0.0, |(seconds, _)| *seconds);
                (seconds - known).abs() <= SETTLED * seconds
            })
    }
}

impl World<'_> {
    /// What items cost with `tools` in the bag, by the processes `allowed`.
    pub fn ledger(
        &self,
        tools: &[ItemId],
        allowed: impl Fn(&Process) -> bool,
    ) -> anyhow::Result<Ledger> {
        self.settle(tools, |prices| self.sources(tools, prices), allowed)
    }

    /// Costs for reference: stone tools, and better ones only for what stone cannot get.
    pub fn reference(&self, stages: &[Stage]) -> anyhow::Result<Ledger> {
        let stone = stages.iter().filter(|stage| stage.level <= 1);
        let tools: Vec<ItemId> = stone.flat_map(|stage| stage.tools.clone()).collect();
        let every: Vec<ItemId> = (self.game.content.items.iter())
            .filter(|(_, _, item)| item.tool.is_some())
            .map(|(id, _, _)| id)
            .collect();
        let gather = |prices: &Prices| {
            let mut sources = self.sources(&tools, prices);
            for (item, source) in self.sources(&every, prices) {
                sources.entry(item).or_insert(source);
            }
            sources
        };
        self.settle(&every, gather, |_| true)
    }

    fn settle(
        &self,
        tools: &[ItemId],
        gather: impl Fn(&Prices) -> BTreeMap<ItemId, Source>,
        allowed: impl Fn(&Process) -> bool,
    ) -> anyhow::Result<Ledger> {
        let mut prices = Prices::default();
        for _ in 0..MAX_ROUNDS {
            let sources = gather(&prices);
            let costs = self.costs(&sources, &allowed)?;
            let next = Prices::of(tools, &costs);
            if next.settled(&prices) {
                return Ok(Ledger {
                    costs,
                    sources,
                    prices: next,
                });
            }
            prices = next;
        }
        bail!("the prices of tools never settle: one costs more than it brings")
    }

    fn costs(
        &self,
        sources: &BTreeMap<ItemId, Source>,
        allowed: impl Fn(&Process) -> bool,
    ) -> anyhow::Result<Costs> {
        let content = &self.game.content;
        let processes = self.processes.iter().filter(|process| allowed(process));
        let processes: Vec<Process> = processes.cloned().collect();
        let seconds = |ticks: u32| f64::from(ticks) / f64::from(TICKS_PER_SECOND);
        // Charcoal burns to make charcoal: a fuel that must be cooked first is left out,
        // or its cost would go round in circles. So is a lava bucket: smelted iron too,
        // and the way to a lava lake has no price here.
        let cooked = |item: ItemId| {
            let made = |p: &Process| p.kind == Kind::Cook && p.result == item;
            let bucket = content
                .items
                .get(item)
                .is_some_and(|i| i.remainder.is_some());
            bucket || !sources.contains_key(&item) && processes.iter().any(made)
        };
        let fuels: BTreeMap<ItemId, f64> = (content.cooking.fuels())
            .filter(|(item, _)| !cooked(*item))
            .map(|(item, ticks)| (item, seconds(ticks)))
            .collect();
        Costs::new(Economy {
            processes,
            gathered: (sources.iter()).map(|(&i, s)| (i, s.seconds())).collect(),
            fuels,
            remainders: (content.items.iter())
                .filter_map(|(item, _, entry)| Some((item, entry.remainder?)))
                .collect(),
            furnace_wait: self.player.furnace_wait,
        })
    }

    /// Uses of a new `tool`.
    pub fn durability(&self, tool: ItemId) -> f64 {
        let uses = self.game.content.items.get(tool).and_then(|i| i.durability);
        f64::from(uses.unwrap_or(u16::MAX))
    }
}
