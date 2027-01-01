//! How many items a block gives on average.

use std::collections::BTreeMap;
use strata_core::content::{ItemId, LootCondition, LootDrop, LootPool, LootTable, ToolDef};

/// Items per block broken with `tool`; `itself` is the block's own item.
pub fn expected(
    table: &LootTable,
    itself: Option<ItemId>,
    tool: Option<&ToolDef>,
) -> BTreeMap<ItemId, f64> {
    let mut items = BTreeMap::new();
    for pool in &table.pools {
        for (item, count) in pool_items(pool, itself, tool) {
            *items.entry(item).or_default() += count;
        }
    }
    items
}

fn pool_items(
    pool: &LootPool,
    itself: Option<ItemId>,
    tool: Option<&ToolDef>,
) -> Vec<(ItemId, f64)> {
    let rolls = f64::from(pool.rolls) * chance(&pool.conditions, tool);
    // An entry left to chance weighs its share of it: exact with one such entry alone.
    let weights: Vec<f64> = (pool.entries.iter())
        .map(|entry| f64::from(entry.weight) * chance(&entry.conditions, tool))
        .collect();
    let total: f64 = weights.iter().sum();
    let entries = pool.entries.iter().zip(weights);
    entries
        .filter_map(|(entry, weight)| {
            let item = match entry.drop {
                LootDrop::Item(item) => item,
                LootDrop::Itself => itself?,
                // Blocks have no coat.
                LootDrop::Coat | LootDrop::Nothing => return None,
            };
            let count = f64::from(entry.count.0 + entry.count.1) / 2.0;
            let expected = rolls * weight / total * count;
            (expected > 0.0).then_some((item, expected))
        })
        .collect()
}

fn chance(conditions: &[LootCondition], tool: Option<&ToolDef>) -> f64 {
    let one = |condition: &LootCondition| holds(condition, tool);
    conditions.iter().map(one).product()
}

fn holds(condition: &LootCondition, tool: Option<&ToolDef>) -> f64 {
    match condition {
        LootCondition::Tool(kind) => f64::from(u8::from(tool.is_some_and(|t| t.is(kind)))),
        LootCondition::Not(inner) => 1.0 - holds(inner, tool),
        LootCondition::Chance(chance) => f64::from(*chance),
        LootCondition::Young | LootCondition::OnFire | LootCondition::Scorched => 0.0,
    }
}
