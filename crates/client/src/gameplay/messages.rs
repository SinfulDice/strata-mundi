//! What the server tells the player's session: welcome, corrections, blocks, inventory.

use super::*;
use crate::render::Renderer;
use strata_protocol::ServerMessage;

impl Gameplay {
    /// Applies one message of the server to the local view of the world.
    pub fn apply(
        &mut self,
        message: ServerMessage,
        renderer: &mut Renderer,
        connection: &ClientConnection,
    ) {
        match message {
            ServerMessage::Welcome {
                dimension,
                body,
                mut movement,
                border,
                inventory,
                mode,
                look,
                day,
                biomes,
            } => {
                self.mode = mode;
                self.interaction.mining.clear();
                let tints = biomes.iter().map(|biome| biome.tints).collect();
                self.view.world.set_biome_tints(tints);
                self.biomes = biomes;
                self.dimension = Some(dimension);
                self.day = Some(DayClock::at(day.time, day.flows));
                self.day_cycle = Some(DayCycle::new(&day.cycle));
                self.border = border;
                (self.camera.yaw, self.camera.pitch) = (look[0], look[1]);
                self.inventory.restore(*inventory);
                movement.auto_jump = self.controls.auto_jump;
                movement.step_up = self.controls.step_up;
                connection.send(ClientMessage::MovementPreferences {
                    auto_jump: movement.auto_jump,
                    step_up: movement.step_up,
                });
                self.player = Some(LocalPlayer::new(*body, *movement));
                self.set_mode(mode);
            }
            ServerMessage::PlayerState {
                sequence,
                body,
                ride,
            } => {
                let (view, info, border) = (&self.view, &self.info, self.border);
                if let Some(player) = &mut self.player {
                    player.reconcile(sequence, (body, ride), |input| {
                        terrain(view, info, border, Some(input))
                    });
                }
            }
            ServerMessage::Column { column, biomes } => self.view.insert(*column, biomes),
            ServerMessage::UnloadColumn(pos) => self.view.remove(pos, renderer),
            ServerMessage::BlockChanged { pos, block } => self.view.receive_block(pos, block),
            ServerMessage::BlockShows { pos, display } => self.view.world.show(pos, display),
            ServerMessage::SignOpened { pos, text } => self.open_sign = Some((pos, text)),
            ServerMessage::Seated(chair) => {
                self.seat = chair;
                self.follow_seat();
                self.face_chair_front();
            }
            ServerMessage::ActionDone(id) => self.view.acknowledge(id),
            ServerMessage::Cracking {
                breaker,
                pos,
                progress,
            } => self.interaction.mining.report(breaker, pos, progress),
            ServerMessage::Inventory(inventory) => self.inventory.receive(*inventory),
            ServerMessage::ContainerOpened(container) => {
                self.container = Some(*container);
                self.container_opened = true;
            }
            ServerMessage::ContainerContents(contents) => {
                if let Some(open) = &mut self.container {
                    open.contents = *contents;
                }
            }
            ServerMessage::ContainerUpgraded { block, upgrades_at } => {
                if let Some(open) = &mut self.container {
                    open.block = block;
                    open.upgrades_at = upgrades_at;
                }
            }
            ServerMessage::MountSheet(sheet) => {
                if let Some(open) = &mut self.container {
                    open.mount = Some(*sheet);
                }
            }
            ServerMessage::ContainerClosed => self.container = None,
            ServerMessage::Tank(tank) => {
                if let Some(open) = &mut self.container {
                    open.tank = tank;
                }
            }
            ServerMessage::Furnace(view) => {
                if let Some(open) = &mut self.container {
                    open.furnace = Some(view);
                    self.furnace_clock.restart();
                }
            }
            message @ (ServerMessage::Crafting(_)
            | ServerMessage::Recipes { .. }
            | ServerMessage::RecipeLearned(_)) => {
                self.crafting.receive(message);
            }
            ServerMessage::Feedback(feedback) => self.feedback.push(feedback),
            ServerMessage::EntitySpawned(state) => {
                (self.view.world.entities).spawn_from(state, &self.info.content);
            }
            ServerMessage::EntityMoved { id, position, yaw } => {
                self.view.world.entities.moved(id, position, yaw);
            }
            ServerMessage::EntityRemoved(id) => {
                self.view.world.entities.remove(id);
                self.interaction.mining.forget(id);
            }
            ServerMessage::EntityLooked { id, yaw, pitch } => {
                self.view.world.entities.looked(id, yaw, pitch);
            }
            ServerMessage::WatchingCreatures(on) => {
                self.creature_watch = on.then(CreatureWatch::default);
            }
            ServerMessage::CreaturePath { id, path } => {
                if let Some(watch) = &mut self.creature_watch {
                    watch.path(id, path);
                }
            }
            ServerMessage::CreatureMind { id, mind } => {
                if let Some(watch) = &mut self.creature_watch {
                    watch.mind(id, mind);
                }
            }
            ServerMessage::EntityPosed { id, posture, scale } => {
                self.view.world.entities.posed(id, posture, scale);
            }
            ServerMessage::EntityLooks { id, looks } => {
                (self.view.world.entities).appears(id, looks, &self.info.content);
            }
            ServerMessage::EntityActed { id, action } => {
                (self.view.world.entities).acted(id, action, &self.info.content);
            }
            ServerMessage::Exploded { at, reach } => {
                (self.view.world.entities).explode(glam::DVec3::from(at), f64::from(reach));
            }
            ServerMessage::Companions(view) => self.companions = *view,
            ServerMessage::Mode(mode) => self.set_mode(mode),
            ServerMessage::Discovery(discovery) => {
                self.knowledge.all = !discovery.stats;
                self.discovery = discovery;
            }
            ServerMessage::Studied(items) => self.knowledge.studied = items.into_iter().collect(),
            ServerMessage::Journal { lines, open } => {
                self.journal = lines;
                self.open_note = open.or(self.open_note.take());
            }
            ServerMessage::StructuralIntegrity(on) => self.structural_integrity = on,
            ServerMessage::Mounted(mount) => {
                self.get_on(mount);
                self.follow_seat();
            }
            ServerMessage::DayTime { time, cycle } => match &mut self.day {
                Some(day) => day.receive(time, cycle),
                None => self.day = Some(DayClock::at(time, cycle)),
            },
            ServerMessage::Vitals(view) => self.receive_vitals(*view),
            ServerMessage::Hurt(hurt) => self.vitals.hit(&hurt, &self.info.content),
            ServerMessage::Died(death) => {
                self.feedback.push(Feedback::ok(&death.message, &[]));
                self.interaction.mining.clear();
                self.death = Some(*death);
            }
            ServerMessage::Respawned => self.death = None,
            ServerMessage::Sleeping(sleeping) => self.sleeping = sleeping,
            ServerMessage::Statistics(stats) => self.statistics = Some(*stats),
            ServerMessage::Struck(strike) => {
                self.interaction.blow_landed();
                self.last_strike = Some((strike, 0.0));
            }
            ServerMessage::Notice(notice) => {
                self.feedback.push(notice.clone());
                self.vitals.notice(notice);
            }
            ServerMessage::Landmarks(landmarks) => self.landmarks = landmarks,
            ServerMessage::Progress(progress) => self.progress = *progress,
            ServerMessage::AdvancementMade(advancement) => self.toasts.push(advancement),
            ServerMessage::Tick { .. } | ServerMessage::Saved => {}
        }
    }
}
