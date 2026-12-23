//! How long an average player takes from nothing to diamond: each step is a list of things
//! to make with the tools already made, its ores mined at the rates measured underground.

use crate::cost::Bill;
use crate::economy::Ledger;
use crate::gear::Stage;
use crate::mining::{World, ore_rate};
use crate::process::{Process, bench_block};
use anyhow::{Context, bail};
use std::collections::BTreeMap;
use strata_core::content::{ItemId, ToolDef};
use strata_core::id::Identifier;

/// One step and the seconds of work it takes.
#[derive(Debug, Clone, Default)]
pub struct Step {
    pub name: String,
    /// Wood, stone… found and broken.
    pub gathering: f64,
    pub mining: f64,
    /// Stairs dug down to the ores, and walked.
    pub stairs: f64,
    /// Crafting and waiting for the furnace.
    pub making: f64,
    /// Ores mined, by index in `World::ores`.
    pub ores: BTreeMap<usize, f64>,
    /// Pickaxes worn out.
    pub worn_out: f64,
}

impl Step {
    pub fn work(&self) -> f64 {
        self.gathering + self.mining + self.stairs + self.making
    }
}

/// The steps in order, and the two moments the targets are about.
#[derive(Debug, Clone)]
pub struct Path {
    pub steps: Vec<Step>,
    pub milestones: Vec<Milestone>,
}

#[derive(Debug, Clone)]
pub struct Milestone {
    pub tier: Identifier,
    /// Hours played until its pickaxe.
    pub first_tool: f64,
    /// Hours played until its tools, sword and armour.
    pub equipped: f64,
}

/// What the player owns so far.
struct Camp {
    tools: Vec<ItemId>,
    blocks: Vec<ItemId>,
}

impl World<'_> {
    pub fn progression(&self, stages: &[Stage]) -> anyhow::Result<Path> {
        let find = |name: &str| {
            let stage = stages.iter().find(|stage| stage.tier.name() == name);
            stage.with_context(|| format!("no tier `{name}`"))
        };
        let (wood, stone) = (find("wood")?, find("stone")?);
        let mut camp = Camp {
            tools: Vec::new(),
            blocks: Vec::new(),
        };
        let table = self.item("strata:crafting_table")?;
        let furnace = self.item("strata:furnace")?;
        let first: Vec<ItemId> = [table].into_iter().chain(wood.pickaxe).collect();
        let mut steps = vec![self.step("établi, pioche en bois", &first, &mut camp)?];
        let gear = [stone.equipment(), vec![furnace]].concat();
        steps.push(self.step("outils en pierre, four", &gear, &mut camp)?);
        let mut milestones = Vec::new();
        for name in ["iron", "diamond"] {
            let stage = find(name)?;
            let pickaxe = stage.pickaxe.context("a tier without a pickaxe")?;
            steps.push(self.step(&format!("première pioche ({name})"), &[pickaxe], &mut camp)?);
            let first_tool = self.hours(&steps);
            let mut rest = stage.equipment();
            rest.retain(|&item| item != pickaxe);
            rest.extend(self.missing_benches(&rest, &camp));
            steps.push(self.step(&format!("tout l'équipement ({name})"), &rest, &mut camp)?);
            milestones.push(Milestone {
                tier: stage.tier.clone(),
                first_tool,
                equipped: self.hours(&steps),
            });
        }
        Ok(Path { steps, milestones })
    }

    /// Hours played for the work of `steps`.
    fn hours(&self, steps: &[Step]) -> f64 {
        steps.iter().map(Step::work).sum::<f64>() * self.player.detours / 3600.0
    }

    pub fn item(&self, id: &str) -> anyhow::Result<ItemId> {
        let found = self.game.content.items.key(&id.parse()?);
        found.with_context(|| format!("no item `{id}`"))
    }

    /// Benches the recipes of `items` need, not in the camp yet.
    fn missing_benches(&self, items: &[ItemId], camp: &Camp) -> Vec<ItemId> {
        let recipes = self.game.content.benches.list().iter();
        let mut benches: Vec<ItemId> = recipes
            .filter(|recipe| items.contains(&recipe.result))
            .filter_map(|recipe| bench_block(self.game, &recipe.bench))
            .filter(|block| !camp.blocks.contains(block))
            .collect();
        benches.sort();
        benches.dedup();
        benches
    }

    /// Makes `items` with what the camp has; they then belong to it. The benches made in
    /// this very step serve it too: they are made first.
    fn step(&self, name: &str, items: &[ItemId], camp: &mut Camp) -> anyhow::Result<Step> {
        let owned: Vec<ItemId> = camp.blocks.iter().chain(items).copied().collect();
        let allowed = |process: &Process| {
            let bench = process.bench.as_ref();
            bench.is_none_or(|b| bench_block(self.game, b).is_some_and(|b| owned.contains(&b)))
        };
        let ledger = self.ledger(&camp.tools, allowed)?;
        let mut bill = Bill::default();
        for &item in items {
            let one = ledger.costs.bill(item);
            let id = self.game.item_id(item);
            bill.add(
                one.with_context(|| format!("{name}: `{id}` out of reach"))?,
                1.0,
            );
        }
        let mut step = Step {
            name: name.to_owned(),
            making: bill.hand + bill.furnace * self.player.furnace_wait,
            ..Step::default()
        };
        for (&item, &count) in &bill.raws {
            let source = ledger
                .sources
                .get(&item)
                .context("a raw item without source")?;
            match self.ore_of(item) {
                Some(ore) => *step.ores.entry(ore).or_default() += count / source.drops,
                None => step.gathering += count * source.seconds(),
            }
        }
        if !step.ores.is_empty() {
            self.mine_all(&mut step, &ledger, &camp.tools)?;
        }
        let tool = |&&item: &&ItemId| self.tool(item).is_some();
        camp.tools.extend(items.iter().filter(tool));
        camp.blocks.extend(items);
        Ok(step)
    }

    fn tool(&self, item: ItemId) -> Option<&ToolDef> {
        self.game.content.items.get(item)?.tool.as_ref()
    }

    /// Fills in the time underground, with whichever pickaxe is quickest once those it
    /// wears out are paid for.
    fn mine_all(&self, step: &mut Step, ledger: &Ledger, tools: &[ItemId]) -> anyhow::Result<()> {
        let plans = tools
            .iter()
            .filter_map(|&pick| self.dig(step, ledger, pick));
        let best = plans.min_by(|a, b| a.work().total_cmp(&b.work()));
        match best {
            Some(best) => *step = best,
            None => bail!("{}: no pickaxe can bring these ores", step.name),
        }
        Ok(())
    }

    /// `step` once dug with `pick`: the slowest ore to find sets where to dig, the others
    /// are taken on the way, or fetched where they lie if that is not enough.
    fn dig(&self, step: &Step, ledger: &Ledger, pick: ItemId) -> Option<Step> {
        let mut needs = step.ores.clone();
        let mut done = step.clone();
        while let Some((ore, seconds)) = self.slowest(&needs, ledger, pick)? {
            let mined = self.mine(self.ores[ore].heights.clone(), self.tool(pick)?);
            for (&other, need) in &mut needs {
                let net = self.net_rate(&mined, other, ledger, pick);
                *need -= net * seconds;
            }
            needs.retain(|&other, need| other != ore && *need > 1e-6);
            done.mining += seconds;
            done.worn_out += mined.wear * seconds / self.durability(pick);
            done.stairs += self.stairs(ore, pick)?;
        }
        Some(done)
    }

    /// The ore taking longest among `needs`; the outer `None` when one is out of reach.
    #[allow(clippy::option_option)]
    fn slowest(
        &self,
        needs: &BTreeMap<usize, f64>,
        ledger: &Ledger,
        pick: ItemId,
    ) -> Option<Option<(usize, f64)>> {
        let mut slowest: Option<(usize, f64)> = None;
        for (&ore, need) in needs {
            let mined = self.mine(self.ores[ore].heights.clone(), self.tool(pick)?);
            let rate = self.net_rate(&mined, ore, ledger, pick);
            if rate <= 0.0 {
                return None;
            }
            if slowest.is_none_or(|(_, seconds)| need / rate > seconds) {
                slowest = Some((ore, need / rate));
            }
        }
        Some(slowest)
    }

    /// Blocks of `ore` per second, less those spent on new pickaxes.
    fn net_rate(
        &self,
        mined: &crate::mining::Yield,
        ore: usize,
        ledger: &Ledger,
        pick: ItemId,
    ) -> f64 {
        let spent: f64 = (ledger.costs.bill(pick).into_iter())
            .flat_map(|bill| &bill.raws)
            .filter(|&(&raw, _)| self.ore_of(raw) == Some(ore))
            .map(|(_, count)| count)
            .sum();
        ore_rate(mined, &self.ores[ore]) - mined.wear / self.durability(pick) * spent
    }

    fn durability(&self, item: ItemId) -> f64 {
        let uses = self.game.content.items.get(item).and_then(|i| i.durability);
        f64::from(uses.unwrap_or(u16::MAX))
    }

    /// Down to the middle of the ore's heights: stairs dug once (three blocks a step),
    /// then walked.
    fn stairs(&self, ore: usize, pick: ItemId) -> Option<f64> {
        let heights = &self.ores[ore].heights;
        let ground = self.survey.ground_height();
        let terrain = &self.game.worldgen.terrain;
        let bottom = heights.start.midpoint(heights.end.min(ground));
        let tool = self.tool(pick);
        let breaking = |block| self.break_seconds(block, tool);
        let soft = f64::from((ground - bottom.max(terrain.deep_level)).max(0));
        let hard = f64::from((terrain.deep_level - bottom).max(0));
        let digging =
            3.0 * (soft * breaking(terrain.stone)? + hard * breaking(terrain.deep_stone)?);
        let walks = 2.0 * self.player.trips;
        let walking = (soft + hard) * std::f64::consts::SQRT_2 / self.player.walk;
        Some(digging + walking * walks)
    }
}
