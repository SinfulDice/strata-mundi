//! Every dye can be made in survival from what the world really generates.

#![allow(clippy::unwrap_used, clippy::expect_used)]

mod common;

use std::collections::{BTreeMap, BTreeSet};
use strata_core::content::BlockId;
use strata_core::content::{Content, ItemId, LootTable};
use strata_core::coords::ColumnPos;
use strata_worldgen::Generator;

/// Columns looked at in each biome, and the area searched for them.
const PER_BIOME: usize = 12;
const STEP: i32 = 64;
const SIDE: i32 = 80;

/// The blocks found in a few columns of each biome and around the deposits.
fn generated(generator: &Generator) -> BTreeSet<BlockId> {
    let mut columns: BTreeMap<String, Vec<ColumnPos>> = BTreeMap::new();
    let column = |x: i32, z: i32| ColumnPos {
        x: x.div_euclid(16),
        z: z.div_euclid(16),
    };
    for i in 0..SIDE * SIDE {
        let (x, z) = ((i % SIDE - SIDE / 2) * STEP, (i / SIDE - SIDE / 2) * STEP);
        let found = columns
            .entry(generator.sample(x, z).1.id.to_string())
            .or_default();
        if found.len() < PER_BIOME {
            found.push(column(x, z));
        }
    }
    let veins = generator.deposits_near((-1000, -1000), (1000, 1000));
    let mut kinds: BTreeMap<usize, usize> = BTreeMap::new();
    let near = veins.iter().filter(|vein| {
        let seen = kinds.entry(vein.feature).or_default();
        *seen += 1;
        *seen <= 3
    });
    let near: Vec<ColumnPos> = near.map(|v| column(v.center.x, v.center.z)).collect();
    let mut blocks = BTreeSet::new();
    for pos in columns.into_values().flatten().chain(near) {
        let column = generator.generate(pos);
        for (x, z) in (0..16u32).flat_map(|x| (0..16u32).map(move |z| (x, z))) {
            blocks.extend((1..320).map(|y| column.get(x, y, z)));
        }
    }
    blocks
}

/// Everything gathered and made from `blocks`, step by step until nothing new comes.
fn obtainable(content: &Content, blocks: &BTreeSet<BlockId>) -> BTreeSet<ItemId> {
    let mut items = BTreeSet::new();
    loop {
        let before = items.len();
        gather(content, blocks, &mut items);
        make(content, &mut items);
        if items.len() == before {
            return items;
        }
    }
}

fn gather(content: &Content, blocks: &BTreeSet<BlockId>, items: &mut BTreeSet<ItemId>) {
    for &id in blocks {
        let block = content.blocks.get(id).unwrap();
        let reach = block
            .tool
            .as_ref()
            .filter(|tool| tool.required)
            .is_none_or(|needed| {
                items.iter().any(|&item| {
                    let tool = content.items.get(item).and_then(|item| item.tool.as_ref());
                    tool.is_some_and(|tool| tool.is(&needed.kind) && tool.level >= needed.level)
                })
            });
        if !reach || block.hardness.is_infinite() || block.hardness < 0.0 {
            continue;
        }
        let itself = content.items.key(content.blocks.identifier(id).unwrap());
        let table = block
            .loot
            .as_ref()
            .map(|loot| content.loot_tables.get(loot));
        let given = match table {
            Some(table) => table.unwrap().possible_items(itself),
            None => LootTable::itself().possible_items(itself),
        };
        items.extend(given);
    }
}

fn make(content: &Content, items: &mut BTreeSet<ItemId>) {
    let have = |items: &BTreeSet<ItemId>, wanted: &[ItemId]| {
        wanted.iter().any(|item| items.contains(item))
    };
    for (_, _, recipe) in content.recipes.iter() {
        if (recipe.ingredients().iter()).all(|i| have(items, i.items())) {
            items.insert(recipe.result);
        }
    }
    for recipe in content.benches.list() {
        if (recipe.ingredients.iter()).all(|(i, _)| have(items, i.items())) {
            items.insert(recipe.result);
        }
    }
    for recipe in content.cooking.recipes() {
        if have(items, recipe.ingredient.items()) {
            items.insert(recipe.result);
        }
    }
    for cutting in content.cooking.cuttings() {
        if have(items, cutting.ingredient.items()) {
            items.insert(cutting.result);
        }
    }
}

#[test]
fn every_dye_and_coloured_block_is_within_reach_in_survival() {
    let (content, worldgen) = common::load();
    let generator = Generator::new(strata_worldgen::Seed(42), worldgen);
    let items = obtainable(&content, &generated(&generator));
    let has = |name: &str| items.contains(&content.items.key(&name.parse().unwrap()).unwrap());
    assert!(!has("strata:bedrock"));
    for dye in content.dyes.iter() {
        assert!(has(&dye.item.to_string()), "{}", dye.item);
        for form in ["wool", "carpet", "terracotta", "concrete_powder", "glass"] {
            let name = format!("strata:{}_{form}", dye.id.name());
            assert!(has(&name), "{name}");
        }
    }
}
