//! The equipment of each material tier, found in the packs by what items do.

use crate::game::Game;
use strata_core::content::{EquipSlot, Item, ItemId};
use strata_core::gear::Tier;
use strata_core::id::Identifier;

/// The tools an equipped player carries (farming has its own rhythm: no hoe).
const KINDS: [&str; 3] = ["pickaxe", "axe", "shovel"];

/// What an equipped player of a tier carries.
#[derive(Debug, Clone)]
pub struct Stage {
    pub tier: Identifier,
    pub level: u8,
    pub pickaxe: Option<ItemId>,
    /// The best tool of each kind of `KINDS`.
    pub tools: Vec<ItemId>,
    pub sword: Option<ItemId>,
    /// The most protective piece of each slot, if the tier has armour.
    pub armor: Vec<ItemId>,
}

/// Every tier, weakest first (mining level, then damage: gold after iron).
pub fn stages(game: &Game) -> Vec<Stage> {
    let mut tiers: Vec<(&Identifier, &Tier)> = game.content.gear.tiers.iter().collect();
    tiers.sort_by_key(|(id, tier)| (tier.level, *id));
    tiers
        .into_iter()
        .map(|(id, t)| stage(game, id, t))
        .collect()
}

fn stage(game: &Game, id: &Identifier, tier: &Tier) -> Stage {
    let items: Vec<(ItemId, &Item)> = (game.content.items.iter())
        .filter(|(_, _, item)| item.gear.tier.as_ref() == Some(id))
        .map(|(key, _, item)| (key, item))
        .collect();
    let fastest = |kind: &str| {
        let speed = |item: &Item| item.tool.as_ref().map_or(0.0, |tool| tool.speed);
        (items.iter())
            .filter(|(_, item)| single_kind(item) == Some(("strata", kind)))
            .max_by(|a, b| speed(a.1).total_cmp(&speed(b.1)))
            .map(|(key, _)| *key)
    };
    let sword = (items.iter()).find(|(_, item)| item.gear.weapon.is_some());
    Stage {
        tier: id.clone(),
        level: tier.level,
        pickaxe: fastest(KINDS[0]),
        tools: KINDS.into_iter().filter_map(fastest).collect(),
        sword: sword.map(|(key, _)| *key),
        armor: heaviest(&items),
    }
}

/// The one kind of a plain tool (a multi-tool has several).
fn single_kind(item: &Item) -> Option<(&str, &str)> {
    match item.tool.as_ref()?.kinds.as_slice() {
        [kind] => Some((kind.namespace(), kind.name())),
        _ => None,
    }
}

fn heaviest(items: &[(ItemId, &Item)]) -> Vec<ItemId> {
    let rank = |item: &Item| {
        let armor = item.gear.armor.as_ref()?;
        // Plates rather than scales when both protect as much.
        Some((armor.protection, (armor.burden.speed * 1000.0) as u32))
    };
    EquipSlot::ARMOR
        .into_iter()
        .filter_map(|slot| {
            (items.iter())
                .filter(|(_, item)| item.equip == Some(slot) && rank(item).is_some())
                .max_by_key(|(_, item)| rank(item))
                .map(|(key, _)| *key)
        })
        .collect()
}

impl Stage {
    /// Its tools, sword and armour: what « equipped » means in the report.
    pub fn equipment(&self) -> Vec<ItemId> {
        let gear = self.tools.iter().chain(&self.sword).chain(&self.armor);
        gear.copied().collect()
    }
}
