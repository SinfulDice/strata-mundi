#![allow(clippy::unwrap_used)]
//! Every result of the stonecutter can be chosen, whatever block of the base pack is laid.

use crate::crafting::ClientCrafting;
use crate::inventory::ClientInventory;
use crate::screens::slots::{SlotsModel, SlotsState};
use crate::ui::{ScreenModel, SlotPress};
use std::collections::BTreeSet;
use std::path::Path;
use strata_core::content::Content;
use strata_core::cooking::cut_choices;
use strata_core::inventory::{Click, CraftGrid, ItemStack};
use strata_core::pack::PackSet;
use strata_protocol::InventoryRequest;

#[test]
fn no_cut_is_out_of_reach() {
    let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../assets/packs");
    let packs = PackSet::discover(&dir, &mut Vec::new());
    let (content, _) = Content::load(&packs, &PackSet::default());
    let mut longest = 0;
    for (item, _, _) in content.items.iter() {
        let mut grid = CraftGrid::new(1);
        grid.slots.slots[0] = Some(ItemStack::new(item, 1, &content.items));
        let mut crafting = ClientCrafting::default();
        crafting.view.cuts = (cut_choices(&content.cooking, &grid).into_iter())
            .map(|(index, r)| (index, ItemStack::new(r.result, r.count, &content.items)))
            .collect();
        crafting.view.grid = grid.slots;
        let all: BTreeSet<u16> = crafting.view.cuts.iter().map(|(index, _)| *index).collect();
        longest = longest.max(all.len());
        assert_eq!(chosen_by_scrolling(&content, &crafting), all);
    }
    assert!(longest > 12, "stone needs scrolling");
}

/// The cuts clicked, going down the list with its button until nothing moves.
fn chosen_by_scrolling(content: &Content, crafting: &ClientCrafting) -> BTreeSet<u16> {
    let mut state = SlotsState::default();
    let mut inventory = ClientInventory::default();
    let mut effects = Vec::new();
    let mut model = SlotsModel {
        knowledge: &Default::default(),
        bears: &[],
        state: &mut state,
        inventory: &mut inventory,
        container: None,
        crafting: Some(crafting),
        levels: None,
        effects: &mut effects,
        content,
        language: "fr",
    };
    loop {
        for index in 0..model.items("cut_choices").len() {
            assert!(model.press("cut_choices", index, SlotPress::Click(Click::Primary)));
        }
        let before = model.items("cut_choices");
        if model.shown("cut_scroll") {
            model.activate("cut_later", 0);
        }
        if model.items("cut_choices") == before {
            break;
        }
    }
    (inventory.take_requests().into_iter())
        .filter_map(|request| match request {
            InventoryRequest::ChooseCut(index) => Some(index),
            _ => None,
        })
        .collect()
}
