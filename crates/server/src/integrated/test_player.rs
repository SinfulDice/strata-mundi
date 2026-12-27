//! A player for end-to-end tests: every move goes through the client's messages, only
//! the ground may be laid beforehand.

#![allow(clippy::unwrap_used)]

use super::*;
use crate::loader::tests::generator;
use crate::persistence::tests::{content, new_world, settings};
use crate::rules::BlockRules;
use strata_core::content::{BlockId, Face, ItemId, RecipeId};
use strata_core::coords::BlockPos;
use strata_core::inventory::{Area, Click, SlotRef};
use strata_core::physics::MoveInput;
use strata_protocol::{ActionId, ClientConnection, InventoryRequest, WorldAction, local_pair};

pub(super) struct Player {
    pub(super) server: IntegratedServer,
    client: ClientConnection,
    content: Arc<Content>,
    rules: BlockRules,
    clicks: u32,
    inputs: u32,
    /// The cell of the player's feet on arrival.
    pub(super) home: BlockPos,
}

impl Player {
    pub(super) fn arrive() -> Self {
        Self::arrive_with(|_| {})
    }

    pub(super) fn arrive_with(edit: impl FnOnce(&mut crate::save::WorldMeta)) -> Self {
        let (saves, folder, mut meta) = new_world(&format!("player-{:?}", thread::current().id()));
        meta.commands = Some(false);
        edit(&mut meta);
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

    pub(super) fn wait_for_ground(&mut self) {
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

    pub(super) fn at(&self, x: i32, y: i32, z: i32) -> BlockPos {
        BlockPos::new(self.home.x + x, self.home.y + y, self.home.z + z)
    }

    pub(super) fn species(&self, name: &str) -> strata_core::content::EntityTypeId {
        self.content.entities.key(&name.parse().unwrap()).unwrap()
    }

    pub(super) fn item(&self, name: &str) -> ItemId {
        self.content.items.key(&name.parse().unwrap()).unwrap()
    }

    pub(super) fn block(&self, name: &str) -> BlockId {
        self.content.blocks.key(&name.parse().unwrap()).unwrap()
    }

    pub(super) fn recipe(&self, name: &str) -> RecipeId {
        self.content.recipes.key(&name.parse().unwrap()).unwrap()
    }

    pub(super) fn knows(&self, name: &str) -> bool {
        self.server.game.knows(self.recipe(name))
    }

    pub(super) fn count(&self, name: &str) -> u32 {
        let item = self.item(name);
        self.server.game.inventory().slots.count(item)
    }

    /// Writes the prepared ground: `name` at the cell, seen from the arrival.
    pub(super) fn lay(&mut self, x: i32, y: i32, z: i32, name: &str) {
        let (pos, block) = (self.at(x, y, z), self.block(name));
        assert!(self.server.loader.set_block(pos, block));
    }

    /// Sends one message the way the client does, and lets the server read it.
    pub(super) fn send(&mut self, message: ClientMessage) {
        assert!(self.client.send(message));
        assert!(self.server.handle_messages());
    }

    pub(super) fn act(&mut self, action: WorldAction) {
        self.clicks += 1;
        let id = ActionId(self.clicks);
        self.send(ClientMessage::Action { id, action });
    }

    pub(super) fn ticks(&mut self, count: u32) {
        for _ in 0..count {
            self.server.tick();
            while let Ok(Some(_)) = self.client.try_recv() {}
        }
    }

    pub(super) fn ask(&mut self, request: InventoryRequest) {
        self.send(ClientMessage::Inventory(request));
    }

    pub(super) fn click(&mut self, slot: SlotRef, click: Click) {
        self.ask(InventoryRequest::Click { slot, click });
    }

    pub(super) fn slot_of(&self, name: &str) -> usize {
        let item = self.item(name);
        let slots = self.server.game.inventory().slots;
        let found = (slots.slots.iter()).position(|s| s.as_ref().is_some_and(|s| s.item == item));
        found.unwrap_or_else(|| panic!("no {name} in the inventory"))
    }

    /// Takes `name` in hand, through the hotbar like any player.
    pub(super) fn hold(&mut self, name: &str) {
        let slot = self.slot_of(name);
        if slot >= 9 {
            self.click(SlotRef::player(slot), Click::HotbarSwap(0));
        }
        let slot = self.slot_of(name);
        self.ask(InventoryRequest::Select(slot as u8));
    }

    /// Walks along the row until the middle of the cell `x` steps from the arrival.
    pub(super) fn walk_to(&mut self, x: i32) {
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

    pub(super) fn step(&mut self, right: f32) {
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
    pub(super) fn mine(&mut self, pos: BlockPos, face: Face, held: Option<&str>) {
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
    pub(super) fn mine_row(&mut self, cells: std::ops::RangeInclusive<i32>, held: Option<&str>) {
        for x in cells {
            self.walk_to(x - 1);
            for y in [1, 0] {
                self.mine(self.at(x, y, 0), Face::West, held);
            }
            self.walk_to(x);
        }
    }

    pub(super) fn place(&mut self, ground: BlockPos, name: &str) {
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

    pub(super) fn open(&mut self, pos: BlockPos) {
        self.act(WorldAction::UseBlock { pos, at: [8; 3] });
        self.ticks(3);
    }

    /// Crafts a known recipe from the book, `times` times.
    pub(super) fn craft_known(&mut self, name: &str, times: u32) {
        assert!(self.knows(name), "{name} should be known from the start");
        let recipe = self.recipe(name);
        for _ in 0..times {
            self.ask(InventoryRequest::FillRecipe { recipe, all: false });
            self.take_result();
        }
    }

    /// Lays a pattern by hand, one item per cell: how an unknown recipe is found.
    pub(super) fn craft_by_trying(&mut self, name: &str, cells: &[(&str, &[usize])]) {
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

    pub(super) fn take_result(&mut self) {
        let result = SlotRef {
            area: Area::CraftResult,
            index: 0,
        };
        self.click(result, Click::Transfer);
    }

    pub(super) fn close(&mut self) {
        self.ask(InventoryRequest::Close);
        self.ticks(1);
    }

    pub(super) fn assert_made(&self, name: &str) {
        let key = (self.content.advancements)
            .key(&name.parse().unwrap())
            .unwrap();
        let done = &self.server.game.progress_state().done;
        assert!(done.contains(&key), "advancement {name} not made");
    }
}
