//! Loot tables (`loot_tables/<name>.ron`): what a broken block gives. A block without a
//! table gives its own item.

use super::registry::{ItemId, Registry};
use super::{Item, ToolDef};
use crate::id::Identifier;
use crate::pack::{PackError, PackSet, Sourced};
use crate::rng::Rng;
use serde::Deserialize;
use std::collections::BTreeMap;
use std::path::Path;

const MAX_ROLLS: u8 = 16;
const MAX_COUNT: u16 = 1024;
const MAX_XP: u32 = 10_000;

/// A table as written in the pack: its pools are rolled one after the other.
#[derive(Debug, Clone, Deserialize)]
#[serde(rename = "LootTable", deny_unknown_fields)]
pub struct LootTableDef {
    pub pools: Vec<PoolDef>,
    /// Experience the break gives as orbs, when the block is harvested.
    #[serde(default)]
    pub experience: Option<LootXp>,
}

/// Between `points.0` and `points.1` points of experience (both included), when all
/// `conditions` hold (a silk touch tool will give none: `Not(SilkTouch)`).
#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(rename = "Experience", deny_unknown_fields)]
pub struct LootXp {
    pub points: (u32, u32),
    #[serde(default)]
    pub conditions: Vec<LootCondition>,
}

/// Picks `rolls` entries, each with a chance proportional to its weight.
#[derive(Debug, Clone, Deserialize)]
#[serde(rename = "Pool", deny_unknown_fields)]
pub struct PoolDef {
    #[serde(default = "one_roll")]
    pub rolls: u8,
    /// The whole pool is skipped unless all hold.
    #[serde(default)]
    pub conditions: Vec<LootCondition>,
    pub entries: Vec<EntryDef>,
}

#[derive(Debug, Clone, Deserialize)]
pub enum EntryDef {
    /// Between `count.0` and `count.1` (both included) of `item`.
    Item {
        item: Identifier,
        #[serde(default = "one_weight")]
        weight: u32,
        #[serde(default = "single")]
        count: (u16, u16),
        #[serde(default)]
        conditions: Vec<LootCondition>,
    },
    /// The broken block's own item.
    Itself {
        #[serde(default = "one_weight")]
        weight: u32,
        #[serde(default = "single")]
        count: (u16, u16),
        #[serde(default)]
        conditions: Vec<LootCondition>,
    },
    /// Nothing at all: its weight is the chance of an empty roll.
    Nothing {
        #[serde(default = "one_weight")]
        weight: u32,
    },
}

/// When a pool or an entry counts. Silk touch and enchantments will join them.
#[derive(Debug, Clone, PartialEq, Deserialize)]
pub enum LootCondition {
    /// The tool breaking the block is of this kind.
    Tool(Identifier),
    /// The inner condition does not hold.
    Not(Box<LootCondition>),
    /// Holds with this probability, from 0 to 1.
    Chance(f32),
}

fn one_roll() -> u8 {
    1
}

fn one_weight() -> u32 {
    1
}

fn single() -> (u16, u16) {
    (1, 1)
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LootDrop {
    Item(ItemId),
    Itself,
    Nothing,
}

#[derive(Debug, Clone, PartialEq)]
pub struct LootEntry {
    pub drop: LootDrop,
    pub weight: u32,
    pub count: (u16, u16),
    pub conditions: Vec<LootCondition>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct LootPool {
    pub rolls: u8,
    pub conditions: Vec<LootCondition>,
    pub entries: Vec<LootEntry>,
}

#[derive(Debug, Clone, PartialEq, Default)]
pub struct LootTable {
    pub pools: Vec<LootPool>,
    pub experience: Option<LootXp>,
}

/// What the roll knows about the break.
#[derive(Debug, Clone, Copy)]
pub struct LootContext<'a> {
    pub tool: Option<&'a ToolDef>,
    /// The broken block's item, for `Itself`.
    pub itself: Option<ItemId>,
}

impl LootCondition {
    fn holds(&self, context: &LootContext<'_>, rng: &mut Rng) -> bool {
        match self {
            Self::Tool(kind) => context.tool.is_some_and(|tool| tool.is(kind)),
            Self::Not(inner) => !inner.holds(context, rng),
            Self::Chance(chance) => rng.unit() < *chance,
        }
    }
}

fn all_hold(conditions: &[LootCondition], context: &LootContext<'_>, rng: &mut Rng) -> bool {
    conditions.iter().all(|c| c.holds(context, rng))
}

impl LootTable {
    /// The default: one of the block's own item.
    pub fn itself() -> Self {
        Self {
            pools: vec![LootPool {
                rolls: 1,
                conditions: Vec::new(),
                entries: vec![LootEntry {
                    drop: LootDrop::Itself,
                    weight: 1,
                    count: (1, 1),
                    conditions: Vec::new(),
                }],
            }],
            experience: None,
        }
    }

    /// Points of experience the break gives (none if a condition fails).
    pub fn roll_experience(&self, context: &LootContext<'_>, rng: &mut Rng) -> u32 {
        let Some(xp) = &self.experience else {
            return 0;
        };
        if !all_hold(&xp.conditions, context, rng) {
            return 0;
        }
        let (low, high) = xp.points;
        let span = u64::from(high.saturating_sub(low)) + 1;
        low + (rng.next_u64() % span) as u32
    }

    /// Items and counts given, in pool order (an item may come several times).
    pub fn roll(&self, context: &LootContext<'_>, rng: &mut Rng) -> Vec<(ItemId, u16)> {
        let mut drops = Vec::new();
        for pool in &self.pools {
            if !all_hold(&pool.conditions, context, rng) {
                continue;
            }
            for _ in 0..pool.rolls {
                drops.extend(pool.roll_once(context, rng));
            }
        }
        drops
    }

    /// Tool kinds some loot needs (`Tool` conditions; those under `Not` are left out):
    /// the wiki says « with shears ».
    pub fn tool_kinds(&self) -> Vec<&Identifier> {
        let mut kinds = Vec::new();
        for pool in &self.pools {
            let entries = pool.entries.iter().flat_map(|e| &e.conditions);
            for condition in pool.conditions.iter().chain(entries) {
                if let LootCondition::Tool(kind) = condition {
                    kinds.push(kind);
                }
            }
        }
        kinds.sort();
        kinds.dedup();
        kinds
    }

    /// Items any roll may give (the wiki lists them); `Itself` stands for `itself`.
    pub fn possible_items(&self, itself: Option<ItemId>) -> Vec<ItemId> {
        let mut items: Vec<ItemId> = self
            .pools
            .iter()
            .flat_map(|pool| &pool.entries)
            .filter_map(|entry| match entry.drop {
                LootDrop::Item(item) => Some(item),
                LootDrop::Itself => itself,
                LootDrop::Nothing => None,
            })
            .collect();
        items.sort();
        items.dedup();
        items
    }
}

impl LootPool {
    fn roll_once(&self, context: &LootContext<'_>, rng: &mut Rng) -> Option<(ItemId, u16)> {
        let open: Vec<&LootEntry> = self
            .entries
            .iter()
            .filter(|entry| entry.weight > 0 && all_hold(&entry.conditions, context, rng))
            .collect();
        let total: u64 = open.iter().map(|entry| u64::from(entry.weight)).sum();
        if total == 0 {
            return None;
        }
        let mut pick = rng.next_u64() % total;
        let entry = open.into_iter().find(|entry| {
            let weight = u64::from(entry.weight);
            let found = pick < weight;
            pick = pick.saturating_sub(weight);
            found
        })?;
        let item = match entry.drop {
            LootDrop::Item(item) => item,
            LootDrop::Itself => context.itself?,
            LootDrop::Nothing => return None,
        };
        let (low, high) = entry.count;
        let span = u64::from(high - low) + 1;
        let count = low + (rng.next_u64() % span) as u16;
        (count > 0).then_some((item, count))
    }
}

pub(super) fn load_loot_tables(
    packs: &PackSet,
    items: &Registry<ItemId, Item>,
    errors: &mut Vec<PackError>,
) -> BTreeMap<Identifier, LootTable> {
    packs
        .layered::<LootTableDef>("loot_tables", errors)
        .into_iter()
        .map(|(id, Sourced { value, source })| {
            let pools = value
                .pools
                .into_iter()
                .map(|pool| resolve_pool(pool, items, &source, errors))
                .collect();
            let experience = value.experience.filter(|xp| {
                check_conditions(&xp.conditions, &source, errors);
                let valid = xp.points.0 <= xp.points.1 && xp.points.1 <= MAX_XP;
                if !valid {
                    let message = format!("`points` must be (min, max) with min ≤ max ≤ {MAX_XP}");
                    errors.push(PackError::invalid(&source, message));
                }
                valid
            });
            (id, LootTable { pools, experience })
        })
        .collect()
}

fn resolve_pool(
    pool: PoolDef,
    items: &Registry<ItemId, Item>,
    source: &Path,
    errors: &mut Vec<PackError>,
) -> LootPool {
    if pool.rolls > MAX_ROLLS {
        errors.push(PackError::invalid(
            source,
            format!("`rolls` is {}, the maximum is {MAX_ROLLS}", pool.rolls),
        ));
    }
    check_conditions(&pool.conditions, source, errors);
    let entries = pool
        .entries
        .into_iter()
        .filter_map(|entry| resolve_entry(entry, items, source, errors))
        .collect();
    LootPool {
        rolls: pool.rolls.min(MAX_ROLLS),
        conditions: pool.conditions,
        entries,
    }
}

fn resolve_entry(
    entry: EntryDef,
    items: &Registry<ItemId, Item>,
    source: &Path,
    errors: &mut Vec<PackError>,
) -> Option<LootEntry> {
    let (drop, weight, count, conditions) = match entry {
        EntryDef::Item {
            item,
            weight,
            count,
            conditions,
        } => {
            let Some(key) = items.key(&item) else {
                errors.push(PackError::invalid(source, format!("unknown item `{item}`")));
                return None;
            };
            (LootDrop::Item(key), weight, count, conditions)
        }
        EntryDef::Itself {
            weight,
            count,
            conditions,
        } => (LootDrop::Itself, weight, count, conditions),
        EntryDef::Nothing { weight } => (LootDrop::Nothing, weight, (0, 0), Vec::new()),
    };
    check_conditions(&conditions, source, errors);
    let (low, high) = count;
    if low > high || high > MAX_COUNT {
        errors.push(PackError::invalid(
            source,
            format!("`count` must be (min, max) with min ≤ max ≤ {MAX_COUNT}"),
        ));
    }
    let high = high.min(MAX_COUNT);
    Some(LootEntry {
        drop,
        weight,
        count: (low.min(high), high),
        conditions,
    })
}

fn check_conditions(conditions: &[LootCondition], source: &Path, errors: &mut Vec<PackError>) {
    for condition in conditions {
        match condition {
            LootCondition::Chance(chance) if !(0.0..=1.0).contains(chance) => {
                errors.push(PackError::invalid(
                    source,
                    "`Chance` must be between 0 and 1",
                ));
            }
            LootCondition::Not(inner) => {
                check_conditions(std::slice::from_ref(inner), source, errors);
            }
            _ => {}
        }
    }
}

/// Blocks naming a table no pack defines.
pub(super) fn check_loot_names(
    references: &[(Identifier, std::path::PathBuf)],
    tables: &BTreeMap<Identifier, LootTable>,
    errors: &mut Vec<PackError>,
) {
    for (table, source) in references {
        if !tables.contains_key(table) {
            let message = format!("unknown loot table `{table}`");
            errors.push(PackError::invalid(source, message));
        }
    }
}

#[cfg(test)]
#[allow(clippy::unwrap_used)]
#[path = "loot_tests.rs"]
mod tests;
