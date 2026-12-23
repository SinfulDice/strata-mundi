//! From a new survival world to the diamond pickaxe through the player's own messages.
//! Only the ground is prepared (trunks and ores in a row, solid rock below): nothing is
//! ever given, and no command is run.

#![allow(clippy::unwrap_used)]

use super::test_player::Player;
use strata_core::content::Face;
use strata_core::cooking::FURNACE_OUTPUT;
use strata_core::inventory::{Click, SlotRef};
use strata_protocol::GameMode;

/// Height of the diamonds, where the packs put their veins.
const DEEP: i32 = 20;
/// Ticks one iron ore takes in a plain furnace.
const SMELTING: u32 = 200;

/// Trunks, rock, coal and iron in a row to the east, on solid rock down to the diamonds.
fn prepare(p: &mut Player) {
    let bottom = DEEP - p.home.y;
    for (x, z) in (-2..=14).flat_map(|x| (-2..=2).map(move |z| (x, z))) {
        for y in bottom - 1..0 {
            p.lay(x, y, z, "strata:stone");
        }
        for y in 0..8 {
            p.lay(x, y, z, "strata:air");
        }
    }
    let row = [
        ("strata:oak_log", 2..=4),
        ("strata:stone", 5..=10),
        ("strata:iron_ore", 12..=13),
    ];
    for (name, cells) in row {
        for (x, y) in cells.flat_map(|x| [(x, 0), (x, 1)]) {
            p.lay(x, y, 0, name);
        }
    }
    p.lay(11, 0, 0, "strata:coal_ore");
    p.lay(11, 1, 0, "strata:coal_ore");
    for (x, z) in [(12, 0), (14, 0), (13, 1)] {
        p.lay(x, bottom, z, "strata:deep_diamond_ore");
    }
}

/// Wood, crafting table, wooden pickaxe.
fn wood_age(p: &mut Player) {
    p.mine_row(2..=4, None);
    assert_eq!(p.count("strata:oak_log"), 6);
    p.craft_known("strata:oak_planks", 6);
    p.craft_known("strata:crafting_table", 2);
    p.craft_known("strata:stick", 2);
    p.close();
    p.place(p.at(3, -1, 1), "strata:crafting_table");
    p.open(p.at(3, 0, 1));
    p.craft_known("strata:wooden_pickaxe", 1);
    p.close();
}

/// Stone pickaxe, furnace, coal and iron ore, then the first ingots.
fn stone_age(p: &mut Player) {
    p.mine_row(5..=10, Some("strata:wooden_pickaxe"));
    assert_eq!(p.count("strata:cobblestone"), 12);
    p.walk_to(4);
    p.open(p.at(3, 0, 1));
    p.craft_known("strata:stone_pickaxe", 1);
    p.craft_known("strata:furnace", 1);
    p.close();
    p.place(p.at(4, -1, 1), "strata:furnace");
    p.mine_row(11..=13, Some("strata:stone_pickaxe"));
    p.walk_to(4);
    p.open(p.at(4, 0, 1));
    for name in ["strata:iron_ore", "strata:coal"] {
        let slot = SlotRef::player(p.slot_of(name));
        p.click(slot, Click::Transfer);
    }
    p.ticks(4 * SMELTING + 20);
    p.click(SlotRef::open(FURNACE_OUTPUT), Click::Transfer);
    p.close();
    assert_eq!(p.count("strata:iron_ingot"), 4);
}

/// Iron pickaxe, straight down to the deep stone, diamonds.
fn iron_age(p: &mut Player) {
    p.open(p.at(3, 0, 1));
    let sticks: &[usize] = &[4, 7];
    p.craft_by_trying(
        "strata:iron_pickaxe",
        &[("strata:iron_ingot", &[0, 1, 2]), ("strata:stick", sticks)],
    );
    p.close();
    p.walk_to(13);
    for y in (DEEP - p.home.y..0).rev() {
        p.mine(p.at(13, y, 0), Face::Up, Some("strata:iron_pickaxe"));
        p.ticks(8);
    }
    let bottom = DEEP - p.home.y;
    for (x, z, face) in [
        (12, 0, Face::East),
        (14, 0, Face::West),
        (13, 1, Face::North),
    ] {
        p.mine(p.at(x, bottom, z), face, Some("strata:iron_pickaxe"));
        p.ticks(20);
    }
    assert_eq!(p.count("strata:diamond"), 3);
    p.place(p.at(12, bottom - 1, 0), "strata:crafting_table");
    p.open(p.at(12, bottom, 0));
    p.craft_by_trying(
        "strata:diamond_pickaxe",
        &[("strata:diamond", &[0, 1, 2]), ("strata:stick", sticks)],
    );
    p.close();
}

#[test]
fn a_new_world_leads_to_the_diamond_pickaxe_without_any_gift() {
    let mut p = Player::arrive();
    prepare(&mut p);
    p.ticks(5);
    assert_eq!(p.server.game.mode(), GameMode::Survival);
    let slots = p.server.game.inventory().slots;
    assert!(slots.slots.iter().all(Option::is_none), "empty-handed");
    wood_age(&mut p);
    stone_age(&mut p);
    iron_age(&mut p);
    assert_eq!(p.count("strata:diamond_pickaxe"), 1);
    assert_eq!(p.server.game.mode(), GameMode::Survival);
    assert!(!p.server.persistence.meta.commands_used);
    for step in [
        "first_log",
        "planks",
        "workbench",
        "wooden_pickaxe",
        "cobblestone",
        "stone_tools",
        "coal",
        "furnace",
        "iron",
        "iron_pickaxe",
        "deep",
        "diamond",
        "diamond_pickaxe",
    ] {
        p.assert_made(&format!("strata:{step}"));
    }
}
