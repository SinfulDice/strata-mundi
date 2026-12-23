#![allow(clippy::unwrap_used)]

use super::super::tests::setup;
use super::*;
use strata_core::content::ItemId;
use strata_core::inventory::{ARMOR, HOTBAR, ItemStack, MAIN};
use strata_core::sky::DayCycle;
use strata_protocol::{GameMode, ServerMessage};

fn item(content: &strata_core::content::Content, name: &str) -> ItemId {
    let id = strata_core::id::Identifier::new("strata", name).unwrap();
    content.items.key(&id).unwrap()
}

#[test]
fn a_kit_equips_the_player_and_marks_the_world() {
    let (mut game, mut meta, content) = setup();
    let mut console = Console {
        game: &mut game,
        meta: &mut meta,
        content: &content,
        cycle: DayCycle::default(),
    };
    let given = console.run("kit iron").feedback;
    assert_eq!(given.key, "command-kit-done");
    assert_eq!(given.args[0].1, "loadout-strata-iron");
    for id in content.loadouts.keys() {
        let key = id.translation_key("loadout");
        for language in ["fr", "en", "lol"] {
            assert_ne!(content.translations.text(language, &key), key, "{language}");
        }
    }
    let unknown = console.run("kit cheese").feedback;
    assert!(unknown.error);
    assert_eq!(unknown.args[1].1, "diamond, iron, start");
    assert_eq!(console.run("kit").feedback.key, "command-usage");
    assert!(meta.commands_used);
    let worn = game.inventory().slots.get(ARMOR.start + 1).cloned();
    assert_eq!(worn.unwrap().item, item(&content, "iron_plate_chestplate"));
    assert!(
        game.inventory()
            .slots
            .contains(item(&content, "iron_pickaxe"))
    );
}

#[test]
fn a_kit_with_a_full_inventory_falls_to_the_ground() {
    let (mut game, mut meta, content) = setup();
    let dirt = item(&content, "dirt");
    let mut full = game.inventory();
    for slot in HOTBAR.chain(MAIN) {
        full.slots.slots[slot] = Some(ItemStack::new(dirt, 64, &content.items));
    }
    game.set_inventory(full);
    let mut console = Console {
        game: &mut game,
        meta: &mut meta,
        content: &content,
        cycle: DayCycle::default(),
    };
    assert!(!console.run("kit start").feedback.error);
    assert_eq!(game.inventory().slots.count(dirt), 64 * 36, "nothing lost");
    let id = strata_core::id::Identifier::new("strata", "start").unwrap();
    let carried = content.loadouts[&id].items.len();
    assert_eq!(game.saved_drops().len(), carried);
}

#[test]
fn know_all_reveals_everything_in_one_answer() {
    let (mut game, mut meta, content) = setup();
    game.set_mode(GameMode::Survival);
    game.take_messages();
    meta.commands = Some(true);
    let mut console = Console {
        game: &mut game,
        meta: &mut meta,
        content: &content,
        cycle: DayCycle::default(),
    };
    let told = console.run("know all").feedback;
    assert_eq!(told.key, "command-know-all");
    assert_ne!(told.args[0].1, "0");
    assert_ne!(told.args[1].1, "0");
    let again = console.run("know all").feedback;
    assert_eq!((&*again.args[0].1, &*again.args[1].1), ("0", "0"));
    assert_eq!(console.run("know nothing").feedback.key, "command-usage");
    assert_eq!(game.known_recipes().len(), content.recipes.len());
    let sword = item(&content, "diamond_sword");
    assert!(game.studies().studied.contains(&sword));
    let announced = game.take_messages().into_iter().filter(|message| {
        !matches!(
            message,
            ServerMessage::Recipes { .. } | ServerMessage::Studied(_)
        )
    });
    assert_eq!(announced.count(), 0, "no notice, no advancement");
}

#[test]
fn both_need_the_world_to_allow_commands() {
    let (mut game, mut meta, content) = setup();
    meta.commands = Some(false);
    let mut console = Console {
        game: &mut game,
        meta: &mut meta,
        content: &content,
        cycle: DayCycle::default(),
    };
    for line in ["kit iron", "know all"] {
        assert_eq!(console.run(line).feedback.key, "command-not-allowed");
    }
}
