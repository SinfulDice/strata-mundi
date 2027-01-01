#![allow(clippy::unwrap_used)]

use super::*;
use crate::content::EquipSlot;
use crate::content::{Item, ItemId, ItemKind, Registry, TextureId};
use crate::inventory::ItemStack;
use crate::pack::PackError;
use crate::upgrade::{Upgrades, stack_stats};
use crate::worn::{Worn, WornStats, worn_stats};
use std::path::Path;
use std::sync::Arc;

fn id(text: &str) -> Identifier {
    text.parse().unwrap()
}

fn iron() -> Tier {
    Tier {
        level: 2,
        speed: 6.0,
        durability: 250,
        damage: 2.0,
        enchantability: 14,
        upgrade_slots: vec![id("strata:craft")],
        armor_durability: Some(15),
        repair: None,
    }
}

fn gear() -> Gear {
    let mut gear = Gear::default();
    let craft = UpgradeSlotFamily { max_per_item: 2 };
    gear.slot_families.insert(id("strata:craft"), craft);
    gear.tiers.insert(id("strata:iron"), iron());
    let heavy = ArmorWeight {
        speed: 0.025,
        stamina: 0.1,
        mana: 0.1,
    };
    gear.weights.insert(id("strata:heavy"), heavy);
    gear.weights
        .insert(id("strata:light"), ArmorWeight::default());
    gear
}

fn fields(tier: Option<&str>) -> GearFields {
    GearFields {
        tier: tier.map(id),
        ..GearFields::default()
    }
}

fn resolve(fields: GearFields) -> (Resolved, Vec<PackError>) {
    let mut errors = Vec::new();
    let resolved = gear().resolve(fields, Path::new("test.ron"), &mut errors);
    (resolved, errors)
}

fn spec(kinds: &[&str]) -> ToolSpec {
    ToolSpec {
        kinds: kinds.iter().map(|kind| id(kind)).collect(),
        level: None,
        speed: None,
        sweep: 0,
    }
}

#[test]
fn a_tier_fills_what_the_tool_leaves_out() {
    let (resolved, errors) = resolve(GearFields {
        tool: Some(spec(&["strata:pickaxe"])),
        ..fields(Some("strata:iron"))
    });
    assert!(errors.is_empty(), "{errors:?}");
    let tool = resolved.tool.unwrap();
    assert_eq!((tool.level, tool.speed), (2, 6.0));
    assert_eq!(resolved.durability, Some(250));
    assert_eq!(resolved.gear.upgrade_slots, vec![id("strata:craft")]);
    assert_eq!(resolved.gear.enchantability, 14);
}

#[test]
fn a_multi_tool_keeps_its_kinds_and_its_own_durability() {
    let (resolved, _) = resolve(GearFields {
        tool: Some(spec(&["strata:pickaxe", "strata:axe", "strata:shovel"])),
        durability: Some(150),
        ..fields(Some("strata:iron"))
    });
    let tool = resolved.tool.unwrap();
    assert_eq!(tool.kinds.len(), 3);
    assert!(tool.is(&id("strata:axe")) && tool.is(&id("strata:shovel")));
    assert_eq!(resolved.durability, Some(150));
}

#[test]
fn weapon_damage_adds_the_tier() {
    let (resolved, _) = resolve(GearFields {
        weapon: Some(WeaponDef {
            damage: 4.0,
            attack_speed: 1.6,
            beheading: 0.0,
        }),
        ..fields(Some("strata:iron"))
    });
    let weapon = resolved.gear.weapon.unwrap();
    assert_eq!(weapon.damage, 6.0);
    assert!((weapon.per_second() - 9.6).abs() < 1e-5);
    assert_eq!(resolved.durability, Some(250));
}

#[test]
fn unknown_tiers_and_weights_are_reported() {
    let (resolved, errors) = resolve(GearFields {
        armor: Some(ArmorDef {
            protection: 3,
            weight: id("strata:feather"),
        }),
        ..fields(Some("strata:mithril"))
    });
    assert_eq!(errors.len(), 2);
    assert!(resolved.gear.armor.is_none() && resolved.gear.tier.is_none());
}

fn armor_items() -> (Registry<ItemId, Item>, ItemId, ItemId) {
    let gear = gear();
    let mut items = Registry::default();
    let mut add = |name: &str, protection, weight: &str| {
        let armor = ArmorDef {
            protection,
            weight: id(weight),
        };
        let resolved = gear.resolve(
            GearFields {
                armor: Some(armor),
                durability: Some(100),
                ..fields(None)
            },
            Path::new("test.ron"),
            &mut Vec::new(),
        );
        let item = Item {
            max_stack: 1,
            category: None,
            kind: ItemKind::Flat(TextureId::MISSING),
            paint: None,
            action: None,
            durability: resolved.durability,
            equip: None,
            tool: None,
            remainder: None,
            bow: None,
            ammo: None,
            kit: None,
            upgrade: None,
            bag: None,
            utility: Default::default(),
            gear: resolved.gear,
        };
        items.insert(id(name), item).unwrap()
    };
    let plate = add("strata:iron_chestplate", 6, "strata:heavy");
    let cap = add("strata:leather_cap", 1, "strata:light");
    (items, plate, cap)
}

fn wearing(stacks: &[ItemStack], items: &Registry<ItemId, Item>) -> WornStats {
    let upgrades = Upgrades::default();
    let stats = stacks
        .iter()
        .map(|stack| (stack, Arc::new(stack_stats(stack, items, &upgrades))));
    worn_stats(stats, items, &Worn::default())
}

#[test]
fn protection_adds_the_pieces_but_not_broken_ones() {
    let (items, plate, cap) = armor_items();
    let worn = [
        ItemStack::new(plate, 1, &items),
        ItemStack::new(cap, 1, &items),
    ];
    assert_eq!(wearing(&worn, &items).protection, 7);
    let mut broken = worn.clone();
    broken[0].wear(100);
    assert!(broken[0].is_broken());
    assert_eq!(wearing(&broken, &items).protection, 1);
}

#[test]
fn heavy_armour_slows_light_armour_does_not() {
    let (items, plate, cap) = armor_items();
    let light = [ItemStack::new(cap, 1, &items)];
    assert_eq!(wearing(&light, &items).burden.speed_factor(), 1.0);
    let heavy: Vec<ItemStack> = (0..4).map(|_| ItemStack::new(plate, 1, &items)).collect();
    let burden = wearing(&heavy, &items).burden;
    assert!((burden.speed_factor() - 0.9).abs() < 1e-5);
    assert!((burden.stamina - 0.4).abs() < 1e-5 && (burden.mana - 0.4).abs() < 1e-5);
    let many: Vec<ItemStack> = (0..40).map(|_| ItemStack::new(plate, 1, &items)).collect();
    assert!(wearing(&many, &items).burden.speed_factor() >= 1.0 - MAX_BURDEN);
}

#[test]
fn an_item_may_list_its_own_upgrade_slots_within_the_limits() {
    let own = |slots: &[&str]| {
        resolve(GearFields {
            upgrade_slots: Some(slots.iter().map(|slot| id(slot)).collect()),
            ..fields(Some("strata:iron"))
        })
    };
    let (none, errors) = own(&[]);
    assert!(none.gear.upgrade_slots.is_empty() && errors.is_empty());
    let (capped, errors) = own(&[
        "strata:craft",
        "strata:craft",
        "strata:craft",
        "strata:rune",
    ]);
    assert_eq!(
        capped.gear.upgrade_slots.len(),
        2,
        "two craft slots at most"
    );
    assert_eq!(errors.len(), 2, "a third craft slot and an unknown family");
    assert_eq!(
        count_slots(&capped.gear.upgrade_slots),
        vec![(&id("strata:craft"), 2)]
    );
}

#[test]
fn armour_without_durability_takes_the_tier_s_share_or_is_an_error() {
    let plate = ArmorDef {
        protection: 6,
        weight: id("strata:heavy"),
    };
    let (chest, errors) = resolve(GearFields {
        armor: Some(plate.clone()),
        equip: Some(EquipSlot::Chest),
        ..fields(Some("strata:iron"))
    });
    assert!(errors.is_empty(), "{errors:?}");
    assert_eq!(chest.durability, Some(15 * 16));
    let (_, errors) = resolve(GearFields {
        armor: Some(plate),
        equip: Some(EquipSlot::Chest),
        ..fields(None)
    });
    assert_eq!(errors.len(), 1, "no tier, no durability");
}
