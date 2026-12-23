//! What each item costs, down to what is found in the world: the quickest way to make it,
//! its raw materials and the time they take.

use crate::process::Process;
use anyhow::{Context, bail};
use std::collections::BTreeMap;
use strata_core::content::ItemId;

/// Costs settle long before this many rounds, unless a loop of recipes gives items away.
const MAX_ROUNDS: usize = 200;
const TINY: f64 = 1e-9;

/// The whole bill of one item.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Bill {
    /// Raw materials by item.
    pub raws: BTreeMap<ItemId, f64>,
    /// Seconds of crafting (gathering aside).
    pub hand: f64,
    /// Seconds of a stone furnace.
    pub furnace: f64,
}

impl Bill {
    pub fn add(&mut self, other: &Self, times: f64) {
        for (&item, count) in &other.raws {
            *self.raws.entry(item).or_default() += count * times;
        }
        self.raws.retain(|_, count| *count > TINY);
        self.hand += other.hand * times;
        self.furnace += other.furnace * times;
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Origin {
    /// Taken from the world.
    Raw,
    /// Index in the processes.
    Made(usize),
}

/// What the costs are worked out from.
pub struct Economy {
    pub processes: Vec<Process>,
    /// Seconds to gather one of each raw item.
    pub gathered: BTreeMap<ItemId, f64>,
    /// Seconds each fuel burns.
    pub fuels: BTreeMap<ItemId, f64>,
    /// What stays when an item is used up (an empty bucket).
    pub remainders: BTreeMap<ItemId, ItemId>,
    /// Share of a furnace's time the player waits for.
    pub furnace_wait: f64,
}

pub struct Costs {
    economy: Economy,
    /// Seconds of the quickest way, by item.
    best: BTreeMap<ItemId, (f64, Origin)>,
    bills: BTreeMap<ItemId, Bill>,
    /// By process, those whose ingredients can be had.
    process_bills: Vec<Option<Bill>>,
}

impl Costs {
    /// Fails when a loop of recipes gives more than it takes.
    pub fn new(economy: Economy) -> anyhow::Result<Self> {
        let gathered = economy.gathered.iter();
        let mut costs = Self {
            best: gathered.map(|(&i, &s)| (i, (s, Origin::Raw))).collect(),
            economy,
            bills: BTreeMap::new(),
            process_bills: Vec::new(),
        };
        let mut rounds = 0;
        while costs.improve() {
            rounds += 1;
            if rounds > MAX_ROUNDS {
                bail!("costs never settle: a loop of recipes gives more than it takes");
            }
        }
        let items: Vec<ItemId> = costs.best.keys().copied().collect();
        for item in items {
            costs.work_out(item, &mut Vec::new())?;
        }
        for process in costs.economy.processes.clone() {
            let possible = costs.process_seconds(&process).is_some();
            let bill = possible.then(|| costs.process_bill(&process, &mut Vec::new()));
            costs.process_bills.push(bill.transpose()?);
        }
        Ok(costs)
    }

    /// One pass over the processes; `true` when a quicker way was found.
    fn improve(&mut self) -> bool {
        let mut changed = false;
        for index in 0..self.economy.processes.len() {
            let process = &self.economy.processes[index];
            let Some(seconds) = self.process_seconds(process) else {
                continue;
            };
            let known = self.best.get(&process.result).map(|(s, _)| *s);
            if known.is_none_or(|known| seconds < known - TINY) {
                (self.best).insert(process.result, (seconds, Origin::Made(index)));
                changed = true;
            }
        }
        changed
    }

    /// Seconds per item made; `None` while an ingredient has no source.
    fn process_seconds(&self, process: &Process) -> Option<f64> {
        let mut seconds = process.hand;
        for (options, count) in &process.inputs {
            seconds += count * self.cheapest(options)?.1;
        }
        if process.furnace > 0.0 {
            let (_, per_second) = self.fuel()?;
            seconds += process.furnace * (per_second + self.economy.furnace_wait);
        }
        Some(seconds / process.count)
    }

    /// Seconds one use of `item` costs, what it leaves deducted.
    fn net_seconds(&self, item: ItemId) -> Option<f64> {
        let (seconds, _) = *self.best.get(&item)?;
        let left = self.economy.remainders.get(&item);
        let given_back = left
            .and_then(|left| self.best.get(left))
            .map_or(0.0, |b| b.0);
        Some((seconds - given_back).max(0.0))
    }

    fn cheapest(&self, options: &[ItemId]) -> Option<(ItemId, f64)> {
        (options.iter())
            .filter_map(|&item| Some((item, self.net_seconds(item)?)))
            .min_by(|a, b| a.1.total_cmp(&b.1))
    }

    /// The cheapest fuel, and what each second of its fire costs.
    fn fuel(&self) -> Option<(ItemId, f64)> {
        (self.economy.fuels.iter())
            .filter_map(|(&item, burn)| Some((item, self.net_seconds(item)? / burn)))
            .min_by(|a, b| a.1.total_cmp(&b.1))
    }

    /// The bill of `item`, kept; `path` is what is being worked out, to find loops.
    fn work_out(&mut self, item: ItemId, path: &mut Vec<ItemId>) -> anyhow::Result<Bill> {
        if let Some(bill) = self.bills.get(&item) {
            return Ok(bill.clone());
        }
        if path.contains(&item) {
            bail!("the cost of item {} needs itself: {path:?}", item.0);
        }
        path.push(item);
        let (_, origin) = *(self.best.get(&item)).context("an ingredient has no source")?;
        let mut bill = Bill::default();
        match origin {
            Origin::Raw => {
                bill.raws.insert(item, 1.0);
            }
            Origin::Made(index) => {
                let process = self.economy.processes[index].clone();
                bill = self.process_bill(&process, path)?;
            }
        }
        path.pop();
        self.bills.insert(item, bill.clone());
        Ok(bill)
    }

    /// The bill of one item made by `process`.
    fn process_bill(&mut self, process: &Process, path: &mut Vec<ItemId>) -> anyhow::Result<Bill> {
        let share = 1.0 / process.count;
        let mut bill = Bill {
            hand: process.hand * share,
            furnace: process.furnace * share,
            ..Bill::default()
        };
        for (options, count) in &process.inputs {
            let (input, _) = self.cheapest(options).context("no ingredient")?;
            self.add_use(&mut bill, input, count * share, path)?;
        }
        if process.furnace > 0.0 {
            let (fuel, _) = self.fuel().context("no fuel")?;
            let burn = self.economy.fuels.get(&fuel).copied().unwrap_or(1.0);
            self.add_use(&mut bill, fuel, process.furnace / burn * share, path)?;
        }
        Ok(bill)
    }

    /// Adds `times` uses of `item`, less what stays of it.
    fn add_use(
        &mut self,
        bill: &mut Bill,
        item: ItemId,
        times: f64,
        path: &mut Vec<ItemId>,
    ) -> anyhow::Result<()> {
        let mut used = self.work_out(item, path)?;
        if let Some(left) = self.economy.remainders.get(&item).copied() {
            let left = self.work_out(left, path)?;
            used.add(&left, -1.0);
        }
        bill.add(&used, times);
        Ok(())
    }

    pub fn processes(&self) -> &[Process] {
        &self.economy.processes
    }

    pub fn origin(&self, item: ItemId) -> Option<Origin> {
        self.best.get(&item).map(|(_, origin)| *origin)
    }

    /// Seconds of the quickest way to one `item`, gathering included.
    pub fn seconds(&self, item: ItemId) -> Option<f64> {
        self.best.get(&item).map(|(seconds, _)| *seconds)
    }

    pub fn bill(&self, item: ItemId) -> Option<&Bill> {
        self.bills.get(&item)
    }

    /// The bill of one item by process `index`, whether it is the quickest way or not;
    /// `None` when an ingredient cannot be had.
    pub fn process_cost(&self, index: usize) -> Option<&Bill> {
        self.process_bills.get(index)?.as_ref()
    }
}

#[cfg(test)]
#[path = "cost_tests.rs"]
mod tests;
