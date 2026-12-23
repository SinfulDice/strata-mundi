//! From a new survival world to the diamond pickaxe through the player's own messages.
//! Only the ground is prepared (trunks and ores in a row, solid rock below): nothing is
//! ever given, and no command is run.

#![allow(clippy::unwrap_used)]

use super::*;
use crate::loader::tests::generator;
use crate::persistence::tests::{content, new_world, settings};
use strata_core::content::{BlockId, Face, ItemId, RecipeId};
use strata_core::cooking::FURNACE_OUTPUT;
use strata_core::coords::BlockPos;
use strata_core::inventory::{Area, Click, SlotRef};
use strata_core::physics::MoveInput;
use strata_protocol::{
    ActionId, ClientConnection, GameMode, InventoryRequest, WorldAction, local_pair,
};

/// Height of the diamonds, where the packs put their veins.
const DEEP: i32 = 20;
/// Ticks one iron ore takes in a plain furnace.
const SMELTING: u32 = 200;

struct Player {
    server: IntegratedServer,
    client: ClientConnection,
    content: Arc<Content>,
    rules: BlockRules,
    clicks: u32,
    inputs: u32,
    /// The cell of the player's feet on arrival.
    home: BlockPos,
}

impl Player {
    fn arrive() -> Self {
        let (saves, folder, mut meta) = new_world("diamond");
        meta.commands = Some(false);
        let content = content();
        let (client, connection) = local_pair();
        let config = ServerConfig {
            dimension: DimensionId("strata:terra".parse().unwrap()),
            generator: generator(&content),
            content: Arc::clone(&content),
            generation_threads: 4,
            view_distance: MIN_VIEW_DISTANCE,
            world: WorldSettings {
                folder: None,
                ..settings(&folder, meta)
            },
        };
        std::fs::remove_dir_all(saves).unwrap();
        let server = IntegratedServer::start(connection, config).unwrap();
        let feet = server.game.player_body().unwrap().position.floor();
        let mut player = Self {
            server,
            client,
            rules: BlockRules::new(&content),
            content,
            clicks: 0,
            inputs: 0,
            home: BlockPos::new(feet.x as i32, feet.y as i32, feet.z as i32),
        };
        player.wait_for_ground();
        player
    }

    fn wait_for_ground(&mut self) {
        let started = Instant::now();
        let corners = [(-2, -2), (-2, 2), (14, -2), (14, 2)].map(|(x, z)| self.at(x, 0, z));
        while (corners.iter()).any(|&pos| self.server.loader.block(pos).is_none()) {
            assert!(started.elapsed().as_secs() < 60, "no terrain came");
            let viewer = Viewer {
                x: f64::from(self.home.x),
                z: f64::from(self.home.z),
                yaw: 0.0,
                view_distance: MIN_VIEW_DISTANCE,
            };
            self.server.stream_columns(&viewer);
            thread::sleep(std::time::Duration::from_millis(5));
        }
    }

    fn at(&self, x: i32, y: i32, z: i32) -> BlockPos {
        BlockPos::new(self.home.x + x, self.home.y + y, self.home.z + z)
    }

    fn item(&self, name: &str) -> ItemId {
        self.content.items.key(&name.parse().unwrap()).unwrap()
    }

    fn block(&self, name: &str) -> BlockId {
        self.content.blocks.key(&name.parse().unwrap()).unwrap()
    }

    fn recipe(&self, name: &str) -> RecipeId {
        self.content.recipes.key(&name.parse().unwrap()).unwrap()
    }

    fn knows(&self, name: &str) -> bool {
        self.server.game.knows(self.recipe(name))
    }

    fn count(&self, name: &str) -> u32 {
        let item = self.item(name);
        self.server.game.inventory().slots.count(item)
    }

    /// Writes the prepared ground: `name` at the cell, seen from the arrival.
    fn lay(&mut self, x: i32, y: i32, z: i32, name: &str) {
        let (pos, block) = (self.at(x, y, z), self.block(name));
        assert!(self.server.loader.set_block(pos, block));
    }

    /// Sends one message the way the client does, and lets the server read it.
    fn send(&mut self, message: ClientMessage) {
        assert!(self.client.send(message));
        assert!(self.server.handle_messages());
    }

    fn act(&mut self, action: WorldAction) {
        self.clicks += 1;
        let id = ActionId(self.clicks);
        self.send(ClientMessage::Action { id, action });
    }

    fn ticks(&mut self, count: u32) {
        for _ in 0..count {
            self.server.tick();
            while let Ok(Some(_)) = self.client.try_recv() {}
        }
    }

    fn ask(&mut self, request: InventoryRequest) {
        self.send(ClientMessage::Inventory(request));
    }

    fn click(&mut self, slot: SlotRef, click: Click) {
        self.ask(InventoryRequest::Click { slot, click });
    }

    fn slot_of(&self, name: &str) -> usize {
        let item = self.item(name);
        let slots = self.server.game.inventory().slots;
        let found = (slots.slots.iter()).position(|s| s.as_ref().is_some_and(|s| s.item == item));
        found.unwrap_or_else(|| panic!("no {name} in the inventory"))
    }

    /// Takes `name` in hand, through the hotbar like any player.
    fn hold(&mut self, name: &str) {
        let slot = self.slot_of(name);
        if slot >= 9 {
            self.click(SlotRef::player(slot), Click::HotbarSwap(0));
        }
        let slot = self.slot_of(name);
        self.ask(InventoryRequest::Select(slot as u8));
    }

    /// Walks along the row until the middle of the cell `x` steps from the arrival.
    fn walk_to(&mut self, x: i32) {
        let goal = f64::from(self.home.x + x) + 0.5;
        for _ in 0..200 {
            let left = goal - self.server.game.player_body().unwrap().position.x;
            if left.abs() < 0.2 {
                return self.step(0.0);
            }
            self.step(left.signum() as f32 * left.abs().min(1.0) as f32);
        }
        panic!("never reached {x}");
    }

    fn step(&mut self, right: f32) {
        self.inputs += 1;
        let input = MoveInput {
            wish: [right, 0.0],
            ..MoveInput::default()
        };
        let sequence = self.inputs;
        self.send(ClientMessage::Input { sequence, input });
        self.ticks(1);
    }

    /// Hits the block as long as `held` needs, then breaks it and lets the item come.
    fn mine(&mut self, pos: BlockPos, face: Face, held: Option<&str>) {
        let tool = held.and_then(|name| {
            self.hold(name);
            let item = self.item(name);
            self.content.items.get(item).unwrap().tool.clone()
        });
        let block = self.server.loader.block(pos).unwrap();
        let needed = self.rules.mining.break_ticks(block, tool.as_ref()).unwrap();
        self.act(WorldAction::StartBreak { pos, face });
        self.ticks(needed.saturating_sub(1));
        assert_eq!(
            self.server.loader.block(pos),
            Some(block),
            "not before time"
        );
        self.act(WorldAction::Break { pos });
        self.ticks(3);
        let left = self.server.loader.block(pos);
        assert_eq!(left, Some(BlockId::AIR), "{pos:?} from {:?}", self.home);
    }

    /// Mines the row from cell `from` to `to`, at foot and head height, following it.
    fn mine_row(&mut self, cells: std::ops::RangeInclusive<i32>, held: Option<&str>) {
        for x in cells {
            self.walk_to(x - 1);
            for y in [1, 0] {
                self.mine(self.at(x, y, 0), Face::West, held);
            }
            self.walk_to(x);
        }
    }

    fn place(&mut self, ground: BlockPos, name: &str) {
        self.hold(name);
        let block = self.block(name);
        self.act(WorldAction::Place {
            against: ground,
            face: Face::Up,
            at: [8, 16, 8],
            block,
        });
        self.ticks(3);
        assert_ne!(
            self.server.loader.block(ground.neighbour(Face::Up)),
            Some(BlockId::AIR)
        );
    }

    fn open(&mut self, pos: BlockPos) {
        self.act(WorldAction::UseBlock { pos, at: [8; 3] });
        self.ticks(3);
    }

    /// Crafts a known recipe from the book, `times` times.
    fn craft_known(&mut self, name: &str, times: u32) {
        assert!(self.knows(name), "{name} should be known from the start");
        let recipe = self.recipe(name);
        for _ in 0..times {
            self.ask(InventoryRequest::FillRecipe { recipe, all: false });
            self.take_result();
        }
    }

    /// Lays a pattern by hand, one item per cell: how an unknown recipe is found.
    fn craft_by_trying(&mut self, name: &str, cells: &[(&str, &[usize])]) {
        assert!(!self.knows(name), "{name} is to be discovered");
        for (ingredient, cells) in cells {
            let from = SlotRef::player(self.slot_of(ingredient));
            self.click(from, Click::Primary);
            for &cell in *cells {
                self.click(SlotRef::craft(cell), Click::Secondary);
            }
            self.click(from, Click::Primary);
        }
        self.take_result();
        assert!(self.knows(name), "{name} is learnt by making it");
    }

    fn take_result(&mut self) {
        let result = SlotRef {
            area: Area::CraftResult,
            index: 0,
        };
        self.click(result, Click::Transfer);
    }

    fn close(&mut self) {
        self.ask(InventoryRequest::Close);
        self.ticks(1);
    }

    fn assert_made(&self, name: &str) {
        let key = (self.content.advancements)
            .key(&name.parse().unwrap())
            .unwrap();
        let done = &self.server.game.progress_state().done;
        assert!(done.contains(&key), "advancement {name} not made");
    }
}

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
