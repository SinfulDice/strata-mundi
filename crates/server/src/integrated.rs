use crate::TickClock;
use crate::commands::Console;
use crate::game::{BlockChange, Game};
use crate::loader::{ColumnLoader, LoadEvent, Viewer};
use crate::persistence::{Persistence, WorldSettings};
use std::sync::Arc;
use std::thread::{self, JoinHandle};
use std::time::Instant;
use strata_core::content::Content;
use strata_core::dimension::DimensionId;
use strata_core::sky::DayCycle;
use strata_protocol::{
    ClientMessage, DAY_TIME_PERIOD, MAX_VIEW_DISTANCE, MIN_VIEW_DISTANCE, ServerConnection,
    ServerMessage,
};
use strata_worldgen::Generator;

mod start;

pub struct ServerConfig {
    pub dimension: DimensionId,
    pub generator: Arc<Generator>,
    pub content: Arc<Content>,
    pub generation_threads: usize,
    pub view_distance: u32,
    pub world: WorldSettings,
}

/// Server running on its own thread in the game process (single player).
pub struct IntegratedServer {
    connection: ServerConnection,
    loader: ColumnLoader,
    game: Game,
    persistence: Persistence,
    dimension: DimensionId,
    view_distance: u32,
    paused: bool,
    tick: u64,
    /// Capture sent with `Disconnect`, written by the final save.
    leaving_icon: Option<Vec<u8>>,
    content: Arc<Content>,
}

impl IntegratedServer {
    pub fn spawn(
        connection: ServerConnection,
        config: ServerConfig,
    ) -> std::io::Result<JoinHandle<()>> {
        thread::Builder::new().name("server".into()).spawn(move || {
            match Self::start(connection, config) {
                Ok(server) => server.run(),
                Err(error) => tracing::error!(%error, "server could not start"),
            }
        })
    }

    fn run(mut self) {
        tracing::info!("integrated server started");
        let mut clock = TickClock::new(Instant::now());
        while self.handle_messages() {
            for _ in 0..clock.due_ticks(Instant::now()) {
                if !self.paused {
                    self.tick();
                }
            }
            thread::sleep(clock.next_tick().saturating_duration_since(Instant::now()));
        }
        self.game.release_cursor();
        let icon = self.leaving_icon.take();
        self.save(icon.as_deref());
        self.game.remove_player();
        tracing::info!(tick = self.tick, "integrated server stopped");
    }

    /// Returns `false` when the client is gone.
    fn handle_messages(&mut self) -> bool {
        while let Ok(received) = self.connection.try_recv() {
            let Some(message) = received else {
                return true;
            };
            let running = self.handle(message);
            self.send_game_messages();
            if !running {
                return false;
            }
        }
        false
    }

    fn handle(&mut self, message: ClientMessage) -> bool {
        match message {
            ClientMessage::Input { sequence, input } => self.game.queue_input(sequence, input),
            ClientMessage::ViewDistance(distance) => {
                self.view_distance = distance.clamp(MIN_VIEW_DISTANCE, MAX_VIEW_DISTANCE);
                self.game.set_view_distance(self.view_distance);
            }
            ClientMessage::CreatureDistance(distance) => self.game.set_creature_distance(distance),
            ClientMessage::CreatureLimit(most) => self.game.set_creature_limit(most),
            ClientMessage::WatchCreatures(on) => self.game.watch_creatures(on),
            ClientMessage::MovementPreferences { auto_jump, step_up } => {
                self.game.set_preferences(auto_jump, step_up);
            }
            ClientMessage::Teleport { feet } => {
                self.game.teleport(feet);
            }
            ClientMessage::Action { id, action } => {
                let changes = self.game.request_action(&mut self.loader, id, action);
                self.broadcast_changes(changes);
            }
            ClientMessage::Inventory(request) => {
                let content = &self.content;
                let names = |item, language: &str| content.item_name(item, language);
                self.game.inventory_request(&self.loader, request, &names);
            }
            ClientMessage::Companions(request) => self.game.companion_request(request),
            ClientMessage::Pause(paused) => self.paused = paused,
            ClientMessage::PlayerName(name) => self.game.set_player_name(&name),
            ClientMessage::Save { icon } => {
                self.save(icon.as_deref());
                self.connection.send(ServerMessage::Saved);
            }
            ClientMessage::Disconnect { icon } => {
                self.leaving_icon = icon;
                return false;
            }
            ClientMessage::Command(line) => self.run_command(&line),
            ClientMessage::WriteSign { pos, text } => {
                self.game.write_sign(&self.loader, pos, &text)
            }
            ClientMessage::AskStatistics => self.game.send_statistics(),
            ClientMessage::Respawn => {
                self.game.respawn(&self.loader);
            }
        }
        true
    }

    fn run_command(&mut self, line: &str) {
        let cycle = self.day_cycle();
        let mut console = Console {
            game: &mut self.game,
            meta: &mut self.persistence.meta,
            content: &self.content,
            cycle,
        };
        let ran = console.run(line);
        tracing::info!(line, answer = %ran.feedback.key, "command");
        self.connection.send(ServerMessage::Feedback(ran.feedback));
        self.send_day_time();
    }

    /// The cycle of the player's dimension, as it is now.
    fn day_cycle(&self) -> DayCycle {
        self.content.day_cycle(&self.dimension)
    }

    fn send_day_time(&self) {
        let meta = &self.persistence.meta;
        self.connection.send(ServerMessage::DayTime {
            time: meta.day_time,
            cycle: meta.day_cycle,
        });
    }

    fn save(&mut self, icon: Option<&[u8]>) {
        self.persistence
            .save(&self.game, &mut self.loader, &self.dimension, icon);
    }

    fn send_game_messages(&mut self) {
        for message in self.game.take_messages() {
            self.connection.send(message);
        }
    }

    fn broadcast_changes(&self, changes: Vec<BlockChange>) {
        for (pos, block) in changes {
            self.connection
                .send(ServerMessage::BlockChanged { pos, block });
        }
    }

    #[tracing::instrument(skip(self), level = "trace")]
    fn tick(&mut self) {
        self.tick += 1;
        let time = self.persistence.meta.day_time as f64;
        let daylight = self.day_cycle().daylight(time);
        self.game.set_daylight(daylight);
        let changes = self.game.tick(&mut self.loader);
        self.broadcast_changes(changes);
        if self.game.take_morning() {
            let meta = &mut self.persistence.meta;
            meta.day_time = self
                .content
                .day_cycle(&self.dimension)
                .next(meta.day_time, strata_core::sky::Moment::Day);
            self.send_day_time();
        }
        self.send_game_messages();
        let due = self.game.take_save_due();
        if self.persistence.count_tick() || due {
            self.save(None);
        }
        if self.tick.is_multiple_of(DAY_TIME_PERIOD) {
            self.send_day_time();
        }
        if let Some(body) = self.game.player_body() {
            self.connection.send(ServerMessage::PlayerState {
                sequence: self.game.last_sequence(),
                body: *body,
                ride: self.game.ridden(),
            });
            let viewer = Viewer {
                x: body.position.x,
                z: body.position.z,
                yaw: self.game.look()[0],
                view_distance: self.view_distance,
            };
            self.stream_columns(&viewer);
        }
        self.connection
            .send(ServerMessage::Tick { tick: self.tick });
    }

    fn stream_columns(&mut self, viewer: &Viewer) {
        for event in self.loader.update(viewer) {
            let message = match event {
                LoadEvent::Loaded(column, biomes) => {
                    let pos = column.pos;
                    self.connection.send(ServerMessage::Column {
                        column: Box::new(column),
                        biomes,
                    });
                    for shown in self.game.column_displays(&self.loader, pos) {
                        self.connection.send(shown);
                    }
                    continue;
                }
                LoadEvent::Unloaded(pos) => ServerMessage::UnloadColumn(pos),
            };
            self.connection.send(message);
        }
    }
}

#[cfg(test)]
mod camp_night_tests;
#[cfg(test)]
mod diamond_tests;
#[cfg(test)]
mod test_player;
