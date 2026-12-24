#![allow(clippy::unwrap_used)]

use super::storage_tests::{item, put, survival};
use strata_core::content::{Content, EquipSlot, Item, ItemId};
use strata_core::inventory::{ARMOR, ItemStack};

/// The items worn only for their looks.
fn clothes(content: &Content) -> Vec<(ItemId, &Item)> {
    let category = "strata:clothes".parse().unwrap();
    let items = content.items.iter();
    let items = items.filter(|(_, _, item)| item.category.as_ref() == Some(&category));
    items.map(|(id, _, item)| (id, item)).collect()
}

#[test]
fn clothes_change_nothing_are_dyed_and_show() {
    let mut w = survival();
    let bare = w.game.equipment();
    let other = survival();
    let content = &other.content;
    let clothes = clothes(content);
    let in_slot = |slot| {
        clothes
            .iter()
            .filter(|(_, i)| i.equip == Some(slot))
            .count()
    };
    assert!(in_slot(EquipSlot::Head) >= 6);
    assert!(clothes.len() >= in_slot(EquipSlot::Head) + 4);
    let body = content.rigs.key(&"strata:player".parse().unwrap()).unwrap();
    for (id, garment) in clothes {
        let name = content.items.identifier(id).unwrap().to_string();
        let slot = garment.equip.unwrap();
        let place = ARMOR.start + EquipSlot::ARMOR.iter().position(|s| *s == slot).unwrap();
        assert_eq!(ItemStack::new(id, 1, &content.items).durability, None);
        assert!(content.dyed_icons.contains_key(&id), "{name} takes no dye");
        let worn = [(slot, id.into())];
        assert!(content.worn_looks.over(&worn, body).count() > 0, "{name}");
        put(&mut w, place, &name, 1);
        let dressed = w.game.equipment();
        assert_eq!(dressed.stats, bare.stats, "{name}");
        assert_eq!(dressed.mobility, bare.mobility, "{name}");
        w.game.with_inventory(|i, _| i.slots.slots[place] = None);
    }
}

/// At a bench, which lists all it makes, or taught by an advancement.
#[test]
fn every_garment_can_be_made_and_its_recipe_found() {
    let w = survival();
    let content = &w.content;
    let taught: Vec<_> = (content.advancements.list.iter())
        .flat_map(|advancement| advancement.reward.recipes.clone())
        .collect();
    for (id, _) in clothes(content) {
        let name = content.items.identifier(id).unwrap();
        let loom = "strata:loom".parse().unwrap();
        let bench = content.benches.of(&loom).any(|(_, r)| r.result == id);
        let mut grid = content.recipes.iter().filter(|(_, _, r)| r.result == id);
        let grid = grid.any(|(recipe, ..)| taught.contains(&recipe));
        assert!(bench || grid, "{name}");
    }
}

#[test]
fn a_flower_teaches_the_first_two_hats() {
    let mut w = survival();
    let knows = |w: &super::tests::World, name: &str| {
        let recipe = w.content.recipes.key(&name.parse().unwrap()).unwrap();
        w.game.known_recipes().contains(&recipe)
    };
    super::advancement_tests::all_but(&mut w, &["strata:flower"]);
    assert!(!knows(&w, "strata:straw_hat"));
    let poppy = ItemStack::new(item(&w, "strata:poppy"), 1, &w.game.rules);
    w.game.give(poppy);
    w.game.take_messages();
    for hat in ["strata:straw_hat", "strata:flower_crown"] {
        assert!(knows(&w, hat), "{hat}");
    }
}
