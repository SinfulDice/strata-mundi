//! Reading `loot_tables/`, and checking what they name.

use super::registry::{ItemId, Registry};
use super::{
    EntryDef, Item, LootCondition, LootDrop, LootEntry, LootPool, LootTable, LootTableDef, PoolDef,
};
use crate::id::Identifier;
use crate::pack::{PackError, PackSet, Sourced};
use std::collections::BTreeMap;
use std::path::Path;

const MAX_ROLLS: u8 = 16;
const MAX_COUNT: u16 = 1024;
const MAX_XP: u32 = 10_000;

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
        EntryDef::Coat {
            weight,
            count,
            conditions,
        } => (LootDrop::Coat, weight, count, conditions),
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

/// Blocks and creatures naming a table no pack defines.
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
