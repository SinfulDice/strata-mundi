#![allow(clippy::unwrap_used)]

use super::*;
use crate::content::Content;
use crate::inventory::{ARMOR, HOTBAR, MAIN};

fn content() -> Content {
    let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../assets/packs");
    let packs = PackSet::discover(&dir, &mut Vec::new());
    Content::load(&packs, &PackSet::default()).0
}

fn id(name: &'static str) -> Identifier {
    Identifier::builtin("strata", name)
}

#[test]
fn every_loadout_of_the_pack_fits_an_empty_inventory() {
    let content = content();
    for name in ["start", "iron", "diamond"] {
        assert!(content.loadouts.contains_key(&id(name)), "{name}");
    }
    for (name, loadout) in &content.loadouts {
        let mut inventory = PlayerInventory::default();
        let left = loadout.equip(&mut inventory, &content.items);
        assert!(left.is_empty(), "{name}: {left:?}");
        for (offset, slot) in EquipSlot::ARMOR.into_iter().enumerate() {
            let worn = inventory.slots.get(ARMOR.start + offset);
            let wanted = (loadout.worn.iter()).any(|&i| content.items.equip(i) == Some(slot));
            assert_eq!(worn.is_some(), wanted, "{name}: {slot:?}");
        }
    }
}

#[test]
fn what_is_there_stays_and_the_rest_is_handed_back() {
    let content = content();
    let loadout = &content.loadouts[&id("iron")];
    let dirt = content.items.key(&id("dirt")).unwrap();
    let cap = content.items.key(&id("leather_cap")).unwrap();
    let mut inventory = PlayerInventory::default();
    for slot in HOTBAR.chain(MAIN) {
        inventory.slots.slots[slot] = Some(ItemStack::new(dirt, 64, &content.items));
    }
    inventory.slots.slots[ARMOR.start] = Some(ItemStack::new(cap, 1, &content.items));
    let left = loadout.equip(&mut inventory, &content.items);
    assert_eq!(inventory.slots.count(dirt), 64 * 36);
    assert_eq!(inventory.slots.get(ARMOR.start).unwrap().item, cap);
    assert!(inventory.slots.get(ARMOR.start + 1).is_some(), "free slot");
    let given: u32 = loadout.items.iter().map(|&(_, n)| u32::from(n)).sum();
    let handed: u32 = left.iter().map(|stack| u32::from(stack.count)).sum();
    assert_eq!(handed, given + 1, "the carried items and the helmet");
}

#[test]
fn mistakes_are_reported() {
    let content = content();
    let items = &content.items;
    let def: LoadoutDef = ron::from_str(
        r#"Loadout(
            worn: ["strata:iron_plate_boots", "strata:leather_boots", "strata:stick"],
            off_hand: Some(("strata:iron_sword", 2)),
            items: [("strata:nothing", 1), ("strata:stick", 0)],
        )"#,
    )
    .unwrap();
    let mut errors = Vec::new();
    let loadout = resolve(def, items, Path::new("test.ron"), &mut errors);
    assert_eq!(errors.len(), 5, "{errors:?}");
    assert_eq!(loadout.items, [(items.key(&id("stick")).unwrap(), 1)]);
    assert_eq!(loadout.off_hand.unwrap().1, 1);
}
