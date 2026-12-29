//! What the player does in the world: moving (predicted), looking, aiming, building,
//! riding boats.

use crate::audio::Audio;
use crate::camera::Camera;
use crate::cinematic::PlayingShot;
use crate::crafting::ClientCrafting;
use crate::creature_watch::CreatureWatch;
use crate::hammer::{held_gear, outline_box};
use crate::input::{Action, InputState};
use crate::interaction::{BlockInfo, Interaction};
use crate::inventory::ClientInventory;
use crate::look::apply_look;
use crate::player::LocalPlayer;
use crate::prediction::predicted_change;
use crate::render::{Outline, Renderer};
use crate::settings::ControlSettings;
use crate::sky::DayClock;
use crate::streaming::WorldView;
use glam::DVec3;
use strata_core::cinematic::Cinematic;
use strata_core::content::{EntityTypeId, HitShape};
use strata_core::coords::BlockPos;
use strata_core::dimension::DimensionId;
use strata_core::physics::{Body, EYE_HEIGHT, Mobility, MoveInput};

use strata_core::sign_text::SignText;
use strata_core::sky::DayCycle;
use strata_protocol::commands::Feedback;
use strata_protocol::{
    BiomeInfo, ClientConnection, ClientMessage, GameMode, InventoryRequest, OpenedContainer,
    WorldAction,
};

mod messages;
mod modes;
mod seat;
mod seen;
mod setup;
mod terrain;
mod toasts;
mod vitals;

use terrain::terrain;
pub use vitals::ClientVitals;

/// Field of view widening while sprinting, and how fast it eases in and out (per second).
const SPRINT_ZOOM: f32 = 1.1;
const ZOOM_SPEED: f32 = 8.0;

pub struct Gameplay {
    pub view: WorldView,
    /// The player's eyes, which aim.
    pub camera: Camera,
    /// What is seen of them, and from where.
    pub seen: seen::Seen,
    /// Sneaking, as last played.
    sneaking: bool,
    pub inventory: ClientInventory,
    pub interaction: Interaction,
    pub info: BlockInfo,
    pub controls: ControlSettings,
    /// Off with "reduce camera effects".
    pub camera_effects: bool,
    /// How hard a hit shakes the camera, in percent (off with "reduce camera effects").
    pub hurt_shake: u32,
    /// A cinematic has the camera; the player stands still meanwhile.
    pub cinematic: Option<PlayingShot>,
    /// Answers to console commands, not shown yet.
    pub feedback: Vec<Feedback>,
    /// Where the player is, from the welcome message.
    pub dimension: Option<DimensionId>,
    /// The world time, once the server has given it.
    pub day: Option<DayClock>,
    /// The server's day cycle (not the client's packs), from the welcome message.
    pub day_cycle: Option<DayCycle>,
    /// The server's biomes, indexed by `BiomeId`.
    pub biomes: Vec<BiomeInfo>,
    /// Told by the server (creative breaks anything).
    mode: GameMode,
    player: Option<LocalPlayer>,
    border: i32,
    /// The container the player opened, as the server last described it.
    pub container: Option<OpenedContainer>,
    /// A container just opened: its screen must come up.
    pub container_opened: bool,
    furnace_clock: crate::furnace::FurnaceClock,
    pub crafting: ClientCrafting,
    /// Survival gauges, hits and eating.
    pub vitals: ClientVitals,
    /// The statistics the server last sent.
    pub statistics: Option<strata_core::stats::Statistics>,
    /// In bed: the screen fades to black.
    pub sleeping: bool,
    /// The last blow landed and the seconds since.
    pub last_strike: Option<(strata_protocol::StrikeView, f32)>,
    /// The player died: the death screen stays until the server says they are back.
    pub death: Option<strata_protocol::DeathView>,
    /// What is still learnt by playing.
    pub discovery: strata_core::discovery::Discovery,
    /// The items whose statistics show (studied, or all of them).
    pub knowledge: strata_core::knowledge::ItemKnowledge,
    /// The world makes blocks out of reach fall (the HUD shows the reach left), looked at
    /// this far around a change.
    pub structural_integrity: Option<u16>,
    /// The reach left by the block about to be placed.
    pub reach: crate::reach::ReachPreview,
    /// The spawn point and the bed, as the server last told them (heading strip, compass).
    pub landmarks: Vec<strata_protocol::Landmark>,
    /// The messages of the journal, in the order read.
    pub journal: Vec<strata_core::id::Identifier>,
    /// A note just read: the journal opens on it.
    pub open_note: Option<strata_core::id::Identifier>,
    /// The sign the server lets the player write on: its screen opens.
    pub open_sign: Option<(BlockPos, SignText)>,
    /// The chair the player sits on.
    pub seat: Option<BlockPos>,
    /// The progress tree as the server last sent it.
    pub progress: strata_protocol::ProgressView,
    /// Debugging: what the creatures nearby do, while it is shown.
    pub creature_watch: Option<CreatureWatch>,
    /// The companions, as the server last told them.
    pub companions: strata_protocol::CompanionsView,
    /// Advancements just made, told in turn.
    pub toasts: toasts::Toasts,
}

impl Gameplay {
    /// Starts `shot` around the player's eyes.
    pub fn play(&mut self, shot: Cinematic) {
        let origin = self.camera.position;
        self.interaction.target = None;
        self.cinematic = Some(PlayingShot::new(shot, origin, &self.camera));
    }

    /// Who the player looks at, as far as their companions may be sent.
    pub fn far_target(&self) -> Option<(strata_protocol::NetEntity, EntityTypeId)> {
        let scene = (&self.view.world, &self.info);
        let id = (self.interaction).far_target(
            self.info.content.companions.chase,
            &self.camera,
            scene,
        )?;
        Some((id, self.view.world.entities.kind(id)?))
    }

    /// The player's own eyes, whatever has the camera.
    pub fn eyes(&self) -> Camera {
        let mut eyes = self.camera.clone();
        if let Some(playing) = &self.cinematic {
            eyes.position = playing.origin();
            [eyes.yaw, eyes.pitch] = playing.look();
        }
        eyes
    }

    pub fn stop_cinematic(&mut self) {
        if let Some(playing) = self.cinematic.take() {
            playing.restore(&mut self.camera);
        }
    }

    /// Player-driven frame: look, move (fixed ticks), aim and build.
    pub fn update(&mut self, dt: f32, input: &InputState, connection: &ClientConnection) {
        self.furnace_clock.follow(self.container.as_mut(), dt);
        if let Some(playing) = &mut self.cinematic {
            if playing.advance(dt, &mut self.camera) {
                self.cancel_breaking(connection);
                return;
            }
            // Over: the eyes are found again in this very image.
            self.stop_cinematic();
        }
        self.sneaking = input.is_held(Action::Sneak);
        apply_look(&mut self.camera, input, dt, &self.controls);
        let acts = self.mode.interacts();
        if acts {
            self.select_hotbar(input);
        }
        if acts && input.just_pressed(Action::Drop) {
            let whole = input.is_held(Action::Sprint);
            self.inventory
                .request(InventoryRequest::DropSelected { whole });
        }
        if acts && input.just_pressed(Action::Backpack) {
            let back = u16::try_from(strata_core::inventory::BACK).unwrap_or(u16::MAX);
            self.inventory.request(InventoryRequest::OpenBag(back));
        }
        let move_input = MoveInput {
            wish: input.movement().to_array(),
            yaw: self.camera.yaw,
            pitch: self.camera.pitch,
            jump: input.is_held(Action::Jump),
            sneak: input.is_held(Action::Sneak),
            sprint: input.is_held(Action::Sprint),
            toggle_flight: false,
            dash: input.just_pressed(Action::Dash),
        };
        self.ease_sprint_zoom(dt, move_input.sprint && move_input.wish != [0.0; 2]);
        self.advance_player(dt, move_input, connection);
        self.carry_mount(dt);
        if let Some(eyes) = self.riding_eyes() {
            self.camera.position = eyes;
        }
        let shake = if self.camera_effects {
            self.hurt_shake
        } else {
            0
        };
        self.camera.shake = self.vitals.shake(shake);
        let intent = if acts {
            self.interaction.update(
                dt,
                &self.camera,
                &self.view.world,
                &self.info,
                input,
                &mut self.inventory,
            )
        } else {
            None
        };
        self.vitals.advance(dt, &self.info.content);
        self.toasts.advance(dt);
        self.vitals.fade_sleep(dt, self.sleeping);
        if let Some((_, age)) = &mut self.last_strike {
            *age += dt;
        }
        let intent = intent
            .or_else(|| acts.then(|| self.fill_or_drink(input)).flatten())
            .or_else(|| acts.then(|| self.use_consumable(input)).flatten());
        self.seen
            .follow_hand(acts && input.just_pressed(Action::Attack), intent);
        if let Some(whistle) = self.interaction.whistled.take() {
            // Its sound has the name of the item.
            let content = &self.info.content;
            let sound = content.items.identifier(whistle);
            let sound = sound.and_then(|name| content.sounds.registry.key(name));
            self.vitals.hear(sound);
            let whistle = strata_protocol::CompanionRequest::Whistle;
            connection.send(strata_protocol::ClientMessage::Companions(whistle));
        }
        if let Some(action) = intent {
            self.send_action(action, connection);
        }
        self.refresh_reach();
    }

    fn refresh_reach(&mut self) {
        let shown = self.controls.reach_preview && self.mode.interacts();
        let Some(radius) = self.structural_integrity.filter(|_| shown) else {
            self.reach.clear();
            return;
        };
        let held = self
            .inventory
            .selected()
            .and_then(|item| self.info.block_of(item));
        self.reach.refresh(crate::reach::Aim {
            world: &self.view.world,
            info: &self.info,
            border: self.border,
            radius,
            target: self.interaction.target,
            held,
            yaw: self.camera.yaw,
        });
    }

    fn advance_player(&mut self, dt: f32, input: MoveInput, connection: &ClientConnection) {
        let terrain = terrain(&self.view, &self.info, self.border, None);
        if let Some(player) = &mut self.player {
            let equipment = self.inventory.equipment(&self.info.content);
            let speed = (self.vitals.view.as_ref())
                .map_or_else(|| equipment.stats.burden.speed_factor(), |view| view.speed);
            let movement = &mut player.movement;
            movement.speed = f64::from(speed.clamp(0.1, 1.0));
            movement.mobility = if movement.gear_mobility {
                equipment.mobility
            } else {
                Mobility::default()
            };
            for (sequence, input) in player.advance(f64::from(dt), input, &terrain) {
                connection.send(ClientMessage::Input { sequence, input });
            }
            self.camera.position = player.eyes();
        }
    }

    /// The aimed block's outline, the cracks of the blocks being broken, and the hits of
    /// this frame (a fragment and a sound each).
    pub fn show_breaking(&mut self, renderer: &mut Renderer, audio: &mut Audio) {
        let overlays = &mut renderer.overlays;
        let world = &self.view.world;
        let content = &self.info.content;
        let gear = held_gear(&self.inventory, content);
        let yaw = self.camera.yaw;
        overlays.outline = (self.interaction.target).map(|hit| {
            let (low, high) = outline_box(hit, &gear, yaw, world, content);
            match self.info.hit_box(world.block_at(hit.block)) {
                Some(HitShape::Shape(shape)) if low == high => Outline::Shape(low, shape),
                _ => Outline::Area(low, high),
            }
        });
        let entities = &world.entities;
        overlays.debug = (self.creature_watch.as_ref())
            .map_or_else(Vec::new, |watch| watch.lines(entities, &self.seen.camera));
        let mining = &mut self.interaction.mining;
        overlays.cracks = mining.draws(world, &self.info, self.seen.camera.position);
        for (pos, face) in mining.hits.drain(..) {
            self.view.particles.block_hit(pos, face, world);
            audio.block_hit(pos, world.block_at(pos));
        }
    }

    /// A screen, a menu or another window took over: a break in progress stops.
    pub fn cancel_breaking(&mut self, connection: &ClientConnection) {
        if let Some(stop) = self.interaction.mining.cancel() {
            self.send_action(stop, connection);
        }
    }

    /// Numbers the click, shows what it should change, and sends it.
    fn send_action(&mut self, action: WorldAction, connection: &ClientConnection) {
        let id = self.view.predictions.next_id();
        let body = self.player_body();
        let creative = self.mode == GameMode::Creative;
        let change = self.view.predictions.may_predict(id).then(|| {
            predicted_change(
                &self.info,
                &self.view.world,
                action,
                body.as_ref(),
                self.camera.yaw,
                creative,
            )
        });
        if let Some((pos, block)) = change.flatten() {
            let after_input = self.player.as_ref().map_or(0, LocalPlayer::last_input);
            self.view.predict(id, pos, block, after_input);
        }
        connection.send(ClientMessage::Action { id, action });
    }

    /// Riding, the eyes follow the mount as drawn, so both move as one.
    fn riding_eyes(&self) -> Option<DVec3> {
        let (feet, _) = self.riding_place()?;
        Some(feet + DVec3::Y * EYE_HEIGHT)
    }

    /// 0 at night, 1 by day (by day until the server gave the time).
    pub fn daylight(&self) -> f32 {
        match (&self.day_cycle, &self.day) {
            (Some(cycle), Some(day)) => cycle.daylight(day.time()),
            _ => 1.0,
        }
    }

    /// The biome under the camera, as the server named it.
    pub fn biome_at_camera(&self) -> Option<&BiomeInfo> {
        let position = self.camera.position;
        let (x, z) = (position.x.floor() as i32, position.z.floor() as i32);
        let id = self.view.world.biome_at(x, z)?;
        self.biomes.get(usize::from(id.0))
    }

    /// The local player's body as predicted, unless sitting or riding.
    pub fn player_body(&self) -> Option<Body> {
        self.player
            .as_ref()
            .filter(|_| !self.is_riding() && self.seat.is_none())
            .map(|player| player.body)
    }

    /// Whether the player rides something (the HUD tells how to get off).
    pub fn is_riding(&self) -> bool {
        self.interaction.mount.is_some()
    }

    fn ease_sprint_zoom(&mut self, dt: f32, sprinting: bool) {
        let target = if sprinting && self.camera_effects {
            SPRINT_ZOOM
        } else {
            1.0
        };
        let blend = (dt * ZOOM_SPEED).min(1.0);
        self.camera.zoom += (target - self.camera.zoom) * blend;
    }

    /// Sends the inventory requests of the frame (from play or from the screens).
    pub fn sync_inventory(&mut self, connection: &ClientConnection) {
        for request in self.inventory.take_requests() {
            connection.send(ClientMessage::Inventory(request));
        }
    }

    /// Scripted camera (benchmarks): the player is teleported along so the world streams.
    pub fn follow_camera(&mut self, connection: &ClientConnection) {
        let feet = self.camera.position - DVec3::Y * EYE_HEIGHT;
        connection.send(ClientMessage::Teleport {
            feet: feet.to_array(),
        });
    }

    fn select_hotbar(&mut self, input: &InputState) {
        for (index, action) in Action::HOTBAR.into_iter().enumerate() {
            if input.just_pressed(action) {
                self.inventory.select(index);
            }
        }
        let buttons = i32::from(input.just_pressed(Action::HotbarNext))
            - i32::from(input.just_pressed(Action::HotbarPrevious));
        self.inventory.scroll(buttons - input.scroll_steps());
    }
}
