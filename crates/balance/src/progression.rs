//! How long an average player takes from nothing to diamond: each step is a list of things
//! to make with the tools already made, its ores mined at the rates measured underground.

use crate::cost::Bill;
use crate::economy::Ledger;
use crate::gear::Stage;
use crate::mining::{World, Yield, ore_rate};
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
    /// Bottom of the stairs dug so far, kept from one step to the next.
    bottom: i32,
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
            bottom: self.survey.ground_height(),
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
            process.stations.is_empty() || process.stations.iter().any(|s| owned.contains(s))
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
            self.mine_all(&mut step, &ledger, camp)?;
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
    fn mine_all(&self, step: &mut Step, ledger: &Ledger, camp: &mut Camp) -> anyhow::Result<()> {
        let picks = camp.tools.iter();
        let plans = picks.filter_map(|&pick| self.dig(step, ledger, pick, camp.bottom));
        let best = plans.min_by(|a, b| a.0.work().total_cmp(&b.0.work()));
        let Some((done, bottom)) = best else {
            bail!("{}: no pickaxe can bring these ores", step.name);
        };
        *step = done;
        camp.bottom = bottom;
        Ok(())
    }

    /// `step` once dug with `pick`, and the bottom of the stairs: the slowest ore to find
    /// sets where to dig, the others are taken on the way, or fetched where they lie if
    /// that is not enough. The ores of the pickaxes worn out are needed too.
    fn dig(&self, step: &Step, ledger: &Ledger, pick: ItemId, bottom: i32) -> Option<(Step, i32)> {
        let bill = ledger.costs.bill(pick)?;
        let mut needs = step.ores.clone();
        for ore in bill.raws.keys().filter_map(|&raw| self.ore_of(raw)) {
            needs.entry(ore).or_default();
        }
        let mut done = step.clone();
        let mut bottom = bottom;
        while let Some((ore, seconds)) = self.slowest(&needs, ledger, pick)? {
            let mined = self.mine(self.ores[ore].heights.clone(), self.tool(pick)?);
            for (&other, need) in &mut needs {
                *need -= self.net_rate(&mined, other, ledger, pick) * seconds;
            }
            needs.insert(ore, 0.0);
            let worn = mined.wear * seconds / self.durability(pick);
            done.mining += seconds;
            done.worn_out += worn;
            done.making += worn * (bill.hand + bill.furnace * self.player.furnace_wait);
            for (raw, count) in &bill.raws {
                if self.ore_of(*raw).is_none() {
                    done.gathering += worn * count * ledger.sources.get(raw)?.seconds();
                }
            }
            let middle = self.middle(ore);
            done.stairs += self.stairs(middle, bottom, pick)?;
            bottom = bottom.min(middle);
        }
        Some((done, bottom))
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
        for (&ore, &need) in needs.iter().filter(|(_, need)| **need > 1e-6) {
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
    fn net_rate(&self, mined: &Yield, ore: usize, ledger: &Ledger, pick: ItemId) -> f64 {
        let spent = ledger.prices.spent(self, pick, &self.ores[ore]);
        ore_rate(mined, &self.ores[ore]) - mined.wear * spent
    }

    /// The height one goes down to for an ore.
    fn middle(&self, ore: usize) -> i32 {
        let heights = &self.ores[ore].heights;
        let ground = self.survey.ground_height();
        heights.start.midpoint(heights.end.min(ground))
    }

    /// Down to `goal`, three blocks dug a step below the stairs already there (`from`),
    /// then the way walked. Each tier has two steps: they share its trips.
    fn stairs(&self, goal: i32, from: i32, pick: ItemId) -> Option<f64> {
        let terrain = &self.game.worldgen.terrain;
        let tool = self.tool(pick);
        let breaking = |block| self.break_seconds(block, tool);
        let soft = f64::from((from - goal.max(terrain.deep_level)).max(0));
        let hard = f64::from((from.min(terrain.deep_level) - goal).max(0));
        let digging =
            3.0 * (soft * breaking(terrain.stone)? + hard * breaking(terrain.deep_stone)?);
        let depth = f64::from((self.survey.ground_height() - goal).max(0));
        let walks = 2.0 * self.player.trips / 2.0;
        let walking = depth * std::f64::consts::SQRT_2 / self.player.walk;
        Some(digging + walking * walks)
    }
}
