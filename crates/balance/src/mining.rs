//! How fast a pickaxe brings ores: the survey's tunnels and caves, dug and walked by the
//! average player.

use crate::game::Game;
use crate::player::Player;
use crate::process::Process;
use crate::survey::Survey;
use std::collections::BTreeMap;
use std::ops::Range;
use strata_core::content::{BlockId, ItemId, TICKS_PER_SECOND, ToolDef};
use strata_worldgen::Feature;

/// One kind of ore of the world: its blocks (in stone, in deep stone) and heights.
#[derive(Debug, Clone)]
pub struct Ore {
    pub blocks: Vec<BlockId>,
    /// Heights worth digging: where it lies in plain stone (softer) when it does.
    pub heights: Range<i32>,
}

pub fn ores(game: &Game) -> Vec<Ore> {
    let deep = game.worldgen.terrain.deep_level;
    let features = game.worldgen.terrain.ores.iter();
    let mut ores: Vec<Ore> = features
        .filter_map(|&index| match game.worldgen.features.get(index)? {
            Feature::Ore {
                block,
                deep_block,
                min_y,
                max_y,
                ..
            } => {
                let low = if *max_y > deep {
                    deep.max(*min_y)
                } else {
                    *min_y
                };
                Some(Ore {
                    blocks: [Some(*block), *deep_block].into_iter().flatten().collect(),
                    heights: low..*max_y,
                })
            }
            _ => None,
        })
        .collect();
    ores.sort_by_key(|ore| game.block_id(ore.blocks[0]));
    ores
}

/// Everything the simulations read, together.
pub struct World<'a> {
    pub game: &'a Game,
    pub survey: &'a Survey,
    pub player: &'a Player,
    pub ores: &'a [Ore],
    pub processes: &'a [Process],
}

/// What a second underground brings.
#[derive(Debug, Clone, Default)]
pub struct Yield {
    /// Ore blocks mined, by block.
    pub ores: BTreeMap<BlockId, f64>,
    /// Blocks broken with the pickaxe: its wear.
    pub wear: f64,
}

impl World<'_> {
    /// Seconds to aim at `block` and break it; `None` when `tool` gets nothing from it.
    pub fn harvest_seconds(&self, block: BlockId, tool: Option<&ToolDef>) -> Option<f64> {
        let entry = self.game.content.blocks.get(block)?;
        if !entry.harvests(tool) {
            return None;
        }
        self.break_seconds(block, tool)
    }

    /// Seconds to aim at `block` and break it, whatever it gives.
    pub fn break_seconds(&self, block: BlockId, tool: Option<&ToolDef>) -> Option<f64> {
        let ticks = self.game.content.blocks.get(block)?.break_ticks(tool)?;
        Some(f64::from(ticks) / f64::from(TICKS_PER_SECOND) + self.player.aim)
    }

    /// The average second at `heights` with `tool`, tunnels and caves together.
    pub fn mine(&self, heights: Range<i32>, tool: &ToolDef) -> Yield {
        let share = self.player.tunnel_share;
        let mut total = Yield::default();
        let parts = [
            (self.tunnel(heights.clone(), tool), share),
            (self.caves(heights, tool), 1.0 - share),
        ];
        for (part, share) in parts {
            total.wear += part.wear * share;
            for (block, rate) in part.ores {
                *total.ores.entry(block).or_default() += rate * share;
            }
        }
        total
    }

    pub fn tunnel(&self, heights: Range<i32>, tool: &ToolDef) -> Yield {
        let layer = self.survey.tunnels_between(heights);
        let mut seconds = layer.metres as f64 / self.player.walk;
        let mut broken = 0.0;
        for (&block, &count) in &layer.dug {
            // Liquids are walked through or blocked, not mined.
            if let Some(each) = self.break_seconds(block, Some(tool)) {
                seconds += each * count as f64;
                broken += count as f64;
            }
        }
        self.with_ores(&layer.ores, seconds, broken, tool)
    }

    pub fn caves(&self, heights: Range<i32>, tool: &ToolDef) -> Yield {
        let hollow = self.survey.caves_between(heights);
        let seconds = hollow.floor as f64 / self.player.cave_floor;
        self.with_ores(&hollow.ores, seconds, 0.0, tool)
    }

    /// Ores the tool cannot harvest are left in the wall.
    fn with_ores(
        &self,
        seen: &BTreeMap<BlockId, u64>,
        mut seconds: f64,
        mut broken: f64,
        tool: &ToolDef,
    ) -> Yield {
        let mut mined = BTreeMap::new();
        for (&block, &count) in seen {
            if let Some(each) = self.harvest_seconds(block, Some(tool)) {
                seconds += each * count as f64;
                broken += count as f64;
                mined.insert(block, count as f64);
            }
        }
        let seconds = seconds.max(1e-9);
        Yield {
            ores: mined.into_iter().map(|(b, n)| (b, n / seconds)).collect(),
            wear: broken / seconds,
        }
    }

    /// Seconds of `heights` for one item of `ore`, whichever of its blocks gives it.
    pub fn ore_seconds(&self, ore: &Ore, tool: &ToolDef) -> Option<f64> {
        let rate = ore_rate(&self.mine(ore.heights.clone(), tool), ore);
        (rate > 0.0).then_some(1.0 / rate)
    }

    /// The ore whose blocks drop `item`.
    pub fn ore_of(&self, item: ItemId) -> Option<usize> {
        self.ores.iter().position(|ore| {
            ore.blocks.iter().any(|&block| {
                let possible = self
                    .game
                    .loot(block)
                    .possible_items(self.game.block_item(block));
                possible.contains(&item)
            })
        })
    }
}

/// Blocks of `ore` per second of `mined`.
pub fn ore_rate(mined: &Yield, ore: &Ore) -> f64 {
    let rate = |block| mined.ores.get(block).copied().unwrap_or(0.0);
    ore.blocks.iter().map(rate).sum()
}
