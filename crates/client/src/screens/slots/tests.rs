#![allow(clippy::unwrap_used)]

use super::*;
use std::path::Path;
use strata_core::coords::BlockPos;
use strata_core::inventory::{Container, MAIN, PlayerInventory, SlotRef};
use strata_core::pack::PackSet;

fn content() -> Content {
    let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../assets/packs");
    let packs = PackSet::discover(&dir, &mut Vec::new());
    Content::load(&packs, &PackSet::default()).0
}

fn item(content: &Content, name: &str) -> ItemId {
    content.items.key(&name.parse().unwrap()).unwrap()
}

#[test]
fn grids_name_the_right_slots_and_clicks_become_requests() {
    let content = content();
    let stone = item(&content, "strata:stone");
    let mut inventory = PlayerInventory::default();
    inventory.slots.slots[MAIN.start + 2] = Some(ItemStack::new(stone, 7, &content.items));
    inventory.toggle_lock(MAIN.start + 2);
    let mut hotbar = ClientInventory::default();
    hotbar.restore(inventory);
    let mut chest = Container::new(27);
    chest.slots[3] = Some(ItemStack::new(stone, 2, &content.items));
    let open = OpenedContainer {
        block: strata_core::content::BlockId(1),
        pos: BlockPos::new(0, 0, 0),
        contents: chest,
        upgrades_at: 27,
        furnace: None,
        bag: None,
        mount: None,
        tank: None,
    };
    let mut state = SlotsState {
        search: "zzz".into(),
        for_container: true,
        ..Default::default()
    };
    let mut effects = Vec::new();
    let mut model = SlotsModel {
        bears: &[],
        knowledge: &strata_core::knowledge::ItemKnowledge {
            all: true,
            ..Default::default()
        },
        state: &mut state,
        inventory: &mut hotbar,
        container: Some(&open),
        crafting: None,
        levels: None,
        effects: &mut effects,
        content: &content,
        language: "en",
    };
    assert_eq!(model.items("main")[2], Some(stone));
    let mark = model.marks("main")[2];
    assert_eq!((mark.count, mark.locked, mark.dim), (7, true, false));
    assert!(model.marks("chest")[3].dim, "the search leaves it out");
    assert_eq!(model.items("chest").len(), 27);
    assert_eq!(model.items("armor").len(), 4);
    assert_eq!(model.slot("chest", 30), None, "past the chest's slots");
    assert!(model.press("main", 2, SlotPress::Click(Click::Transfer)));
    model.activate("deposit", 0);
    model.quick_slot("chest", 3, 4);
    let requests = hotbar.take_requests();
    assert_eq!(
        requests,
        vec![
            InventoryRequest::Click {
                slot: SlotRef::player(MAIN.start + 2),
                click: Click::Transfer,
            },
            InventoryRequest::QuickDeposit,
            InventoryRequest::Click {
                slot: SlotRef::open(3),
                click: Click::HotbarSwap(4),
            },
        ]
    );
}

#[test]
fn a_creature_that_carries_nothing_shows_its_pieces_and_no_chest() {
    let content = content();
    let collar = item(&content, "strata:gold_collar");
    for (load, places) in [(0, 3), (9, 2)] {
        let mut contents = Container::new(load + places);
        contents.slots[load] = Some(ItemStack::new(collar, 1, &content.items));
        let wolf = content.entities.key(&"strata:wolf".parse().unwrap());
        let open = OpenedContainer {
            block: strata_core::content::BlockId(1),
            pos: BlockPos::new(0, 0, 0),
            contents,
            upgrades_at: load as u16,
            furnace: None,
            bag: None,
            mount: Some(strata_protocol::MountSheet {
                kind: wolf.unwrap(),
                speed: None,
                jump: None,
                health: None,
                companion: None,
            }),
            tank: None,
        };
        let mut model = SlotsModel {
            knowledge: &strata_core::knowledge::ItemKnowledge::default(),
            bears: &[],
            state: &mut SlotsState::default(),
            inventory: &mut ClientInventory::default(),
            container: Some(&open),
            crafting: None,
            levels: None,
            effects: &mut Vec::new(),
            content: &content,
            language: "fr",
        };
        let bare = load == 0;
        let shown = ["gear_side", "chest_side", "storage_side"].map(|id| model.shown(id));
        assert_eq!(shown, [bare, !bare, !bare]);
        assert_eq!(model.items("gear").len(), places);
        assert_eq!(model.items("gear")[0], Some(collar));
        assert_eq!(
            model.slot("gear", 0).map(|slot| usize::from(slot.index)),
            Some(load)
        );
        assert!(model.tooltip("gear", 1).is_some());
        assert!(model.press("gear", 0, SlotPress::Click(Click::Transfer)));
    }
}

#[test]
fn the_anvil_lists_what_the_item_laid_can_take() {
    let content = content();
    let anvil = content
        .blocks
        .key(&"strata:anvil".parse().unwrap())
        .unwrap();
    let sword = item(&content, "strata:iron_sword");
    let mut crafting = ClientCrafting::default();
    crafting.view.station = Some((anvil, BlockPos::new(0, 0, 0)));
    crafting.view.grid = Container::new(2);
    crafting.view.grid.slots[0] = Some(ItemStack::new(sword, 1, &content.items));
    let mut hotbar = ClientInventory::default();
    let mut state = SlotsState::default();
    let mut effects = Vec::new();
    let mut model = SlotsModel {
        bears: &[],
        knowledge: &strata_core::knowledge::ItemKnowledge {
            all: true,
            ..Default::default()
        },
        state: &mut state,
        inventory: &mut hotbar,
        container: None,
        crafting: Some(&crafting),
        levels: None,
        effects: &mut effects,
        content: &content,
        language: "fr",
    };
    assert!(model.shown("anvil_side") && !model.shown("table_side"));
    let copper = item(&content, "strata:copper_ingot");
    let iron = item(&content, "strata:iron_ingot");
    assert_eq!(model.items("anvil_choices"), [Some(iron), Some(copper)]);
    let tooltip = model.tooltip("anvil_choices", 1).unwrap();
    assert!(
        tooltip.contains("Aiguisage 1") && tooltip.contains("2 niveaux"),
        "{tooltip}"
    );
    assert_eq!(model.slot("anvil", 1).map(|s| s.index), Some(1));
    assert!(!model.shown("anvil_scroll"), "two upgrades fit");
    model.scroll("anvil_choices", 3);
    assert_eq!(model.items("anvil_choices").len(), 2, "nothing to scroll");
    let tip = model.tooltip("anvil", 1).unwrap();
    assert!(
        tip.contains("matériau"),
        "an empty cell says what goes there: {tip}"
    );
    assert!(model.press("anvil_choices", 1, SlotPress::Click(Click::Primary)));
    model.activate("anvil_repair", 0);
    let sharpening = content
        .upgrades
        .index_of(&"strata:sharpening".parse().unwrap());
    assert_eq!(
        hotbar.take_requests(),
        [
            InventoryRequest::ChooseUpgrade(sharpening),
            InventoryRequest::ChooseUpgrade(None)
        ]
    );
}

#[test]
fn the_anvil_price_is_green_when_affordable_and_red_otherwise() {
    let content = content();
    let anvil = content
        .blocks
        .key(&"strata:anvil".parse().unwrap())
        .unwrap();
    let sword = item(&content, "strata:iron_sword");
    let mut crafting = ClientCrafting::default();
    crafting.view.station = Some((anvil, BlockPos::new(0, 0, 0)));
    crafting.view.grid = Container::new(2);
    crafting.view.grid.slots[0] = Some(ItemStack::new(sword, 1, &content.items));
    crafting.view.result = Some(ItemStack::new(sword, 1, &content.items));
    crafting.view.chosen = Some(0);
    crafting.view.cost = Some(4);
    let mut hotbar = ClientInventory::default();
    let mut state = SlotsState::default();
    let mut effects = Vec::new();
    let mut model = SlotsModel {
        bears: &[],
        knowledge: &strata_core::knowledge::ItemKnowledge {
            all: true,
            ..Default::default()
        },
        state: &mut state,
        inventory: &mut hotbar,
        container: None,
        crafting: Some(&crafting),
        levels: Some(3),
        effects: &mut effects,
        content: &content,
        language: "fr",
    };
    let short = model.text("anvil_note").unwrap();
    assert!(short.contains("<c:bad>4") && short.contains('3'), "{short}");
    model.levels = Some(4);
    let ready = model.text("anvil_note").unwrap();
    assert!(ready.contains("<c:good>4"), "{ready}");
    model.levels = None;
    assert!(
        model.text("anvil_note").unwrap().contains("<c:good>"),
        "creative"
    );
}

#[test]
fn an_unknown_piece_hides_the_protection_total_and_its_uses() {
    let content = content();
    let cap = item(&content, "strata:leather_cap");
    let tunic = item(&content, "strata:leather_tunic");
    let mut inventory = PlayerInventory::default();
    let armor = strata_core::inventory::ARMOR.start;
    inventory.slots.slots[armor] = Some(ItemStack::new(cap, 1, &content.items));
    inventory.slots.slots[armor + 1] = Some(ItemStack::new(tunic, 1, &content.items));
    let mut hotbar = ClientInventory::default();
    hotbar.restore(inventory);
    let mut knowledge = strata_core::knowledge::ItemKnowledge::default();
    knowledge.studied.insert(cap);
    let mut state = SlotsState::default();
    let mut effects = Vec::new();
    let model = SlotsModel {
        knowledge: &knowledge,
        bears: &[],
        state: &mut state,
        inventory: &mut hotbar,
        container: None,
        crafting: None,
        levels: None,
        effects: &mut effects,
        content: &content,
        language: "en",
    };
    let cap_points = content
        .items
        .get(cap)
        .unwrap()
        .gear
        .armor
        .as_ref()
        .unwrap()
        .protection;
    let text = model.text("protection").unwrap();
    assert!(text.contains(&format!("{cap_points}+?")), "{text}");
    let tunic_tip = model.tooltip("armor", 1).unwrap();
    assert!(!tunic_tip.contains("Uses:"), "{tunic_tip}");
    let cap_tip = model.tooltip("armor", 0).unwrap();
    assert!(cap_tip.contains("Uses:"), "{cap_tip}");
}

#[test]
fn the_appearance_panel_opens_names_its_slots_and_hides_pieces() {
    let content = content();
    let cap = item(&content, "strata:leather_cap");
    let mut inventory = PlayerInventory::default();
    inventory.slots.slots[strata_core::inventory::LOOKS.start] =
        Some(ItemStack::new(cap, 1, &content.items));
    inventory.hide(strata_core::content::EquipSlot::Belt, true);
    let mut hotbar = ClientInventory::default();
    hotbar.restore(inventory);
    let (mut state, mut effects) = (SlotsState::default(), Vec::new());
    let mut model = SlotsModel {
        knowledge: &Default::default(),
        bears: &[],
        state: &mut state,
        inventory: &mut hotbar,
        container: None,
        crafting: None,
        levels: None,
        effects: &mut effects,
        content: &content,
        language: "en",
    };
    assert!(!model.shown("wardrobe_side"));
    model.activate("look_open", 0);
    assert!(model.shown("wardrobe_side"));
    assert_eq!(model.items("looks"), [Some(cap), None, None, None, None]);
    assert!(model.tooltip("looks", 4).unwrap().starts_with("Cloak"));
    assert_eq!(model.text("ui-look-head").unwrap(), "Head: yes");
    assert_eq!(model.text("ui-look-belt").unwrap(), "Belt: no");
    model.activate("ui-look-head", 0);
    model.activate("ui-look-belt", 0);
    let asked = |piece, hidden| InventoryRequest::HidePiece { piece, hidden };
    use strata_core::content::EquipSlot::{Belt, Head};
    assert_eq!(
        hotbar.take_requests(),
        [asked(Head, true), asked(Belt, false)]
    );
}
