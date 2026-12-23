//! What is seen of the player and from where: the camera of the chosen view, their arms
//! or their body.

use super::{Gameplay, terrain::terrain};
use crate::avatar::{Avatar, PlayerFrame, Surroundings, posture_of};
use crate::camera::Camera;
use crate::entities::shortest_turn;
use crate::held_light::held_level;
use crate::render::Renderer;
use crate::seats::chair_seat;
use crate::settings::{GraphicsSettings, InterfaceSettings};
use crate::view_camera::{ViewCamera, ViewMode};
use glam::DVec3;
use strata_core::content::Content;
use strata_core::coords::BlockPos;
use strata_core::inventory::OFFHAND;
use strata_core::physics::EYE_HEIGHT;
use strata_protocol::{EntityAction, GameMode, PlayerView, Posture, Task, WorldAction};

pub struct Seen {
    /// The view chosen, and how far the camera goes.
    pub mode: ViewMode,
    pub distance: f64,
    /// The arms sway with the steps.
    pub sway: bool,
    /// Where this image is seen from; aiming stays with `Gameplay::camera`.
    pub camera: Camera,
    follow: ViewCamera,
    avatar: Avatar,
    /// Seconds since the feet left the ground.
    off_ground: f32,
    /// The arm strikes in this image.
    swing: bool,
    /// Seconds left of the last hit, to notice the next one.
    hurt: f32,
}

impl Seen {
    pub fn new(camera: Camera) -> Self {
        Self {
            mode: ViewMode::First,
            distance: 4.0,
            sway: true,
            camera,
            follow: ViewCamera::default(),
            avatar: Avatar::default(),
            off_ground: 0.0,
            swing: false,
            hurt: 0.0,
        }
    }

    pub fn configure(&mut self, interface: &InterfaceSettings) {
        self.mode = interface.view;
        self.distance = f64::from(interface.camera_distance);
        self.sway = interface.view_bobbing && !interface.reduce_camera_effects;
    }

    /// The arm strikes at each click and each thing done, but for what lasts (breaking,
    /// eating).
    pub(super) fn follow_hand(&mut self, clicked: bool, done: Option<WorldAction>) {
        let lasts = |action| {
            matches!(
                action,
                WorldAction::StartBreak { .. }
                    | WorldAction::StopBreak
                    | WorldAction::StartUse { .. }
                    | WorldAction::StopUse
            )
        };
        self.swing |= done.map_or(clicked, |action| !lasts(action));
    }
}

impl Gameplay {
    /// The view of this image: through the eyes for a spectator, one asleep, a cinematic.
    fn view_mode(&self) -> ViewMode {
        let own = self.mode == GameMode::Spectator || self.sleeping || self.cinematic.is_some();
        if own { ViewMode::First } else { self.seen.mode }
    }

    /// Whether the crosshair is where the player aims.
    pub fn aims_ahead(&self) -> bool {
        self.view_mode() != ViewMode::Front
    }

    /// Places the camera of this image.
    pub fn look_from(&mut self, dt: f32) {
        let view = (self.view_mode(), self.seen.distance);
        let terrain = terrain(&self.view, &self.info, self.border, None);
        let solids = |x, y, z| strata_core::physics::Terrain::shape(&terrain, x, y, z);
        self.seen.camera = self.seen.follow.place(&self.camera, view, dt, &solids);
    }

    /// Moves the player's body and arms on, and adds them to the image.
    pub fn show_player(
        &mut self,
        dt: f32,
        content: &Content,
        graphics: &GraphicsSettings,
        renderer: &mut Renderer,
    ) {
        renderer.models.in_hand.clear();
        let visible = self.mode != GameMode::Spectator && !self.sleeping;
        let Some(frame) = self.player_frame(content, dt).filter(|_| visible) else {
            self.seen.avatar = Avatar::default();
            return;
        };
        self.act_out(content);
        let avatar = &mut self.seen.avatar;
        avatar.advance(content, &frame, dt, graphics.animation_quality);
        let eyes = frame.feet + DVec3::Y * EYE_HEIGHT;
        let cell = eyes.floor().as_ivec3();
        let light = (self.view.world).light_at(BlockPos::new(cell.x, cell.y, cell.z));
        let level = graphics
            .held_light
            .level(held_level(&self.inventory, content));
        let around = Surroundings {
            content,
            camera: &self.seen.camera,
            eyes: if self.cinematic.is_some() {
                eyes
            } else {
                self.camera.position
            },
            light,
            hand_light: f32::from(level),
            hands: self.cinematic.is_none() && self.death.is_none(),
        };
        avatar.show(&around, renderer);
    }

    /// Blows given, blows taken, death and return.
    fn act_out(&mut self, content: &Content) {
        let seen = &mut self.seen;
        if self.death.is_none() && seen.avatar.is_dead() {
            seen.avatar = Avatar::default();
        }
        if std::mem::take(&mut seen.swing) {
            seen.avatar.act(content, EntityAction::Attack);
        }
        if self.vitals.hurt > seen.hurt {
            seen.avatar.act(content, EntityAction::Hurt);
        }
        seen.hurt = self.vitals.hurt;
        if self.death.is_some() {
            seen.avatar.act(content, EntityAction::Die);
        }
    }

    fn player_frame(&mut self, content: &Content, dt: f32) -> Option<PlayerFrame> {
        let player = self.player.as_ref()?;
        let chair = (self.seat).and_then(|at| chair_seat(content, &self.view.world, at));
        let boat = self.riding_place();
        let seat = chair.or(boat);
        let terrain = terrain(&self.view, &self.info, self.border, None);
        self.seen.off_ground = match player.body.on_ground {
            true => 0.0,
            false => self.seen.off_ground + dt,
        };
        let posture = match seat {
            Some(_) => Posture::Sitting,
            None => posture_of(&player.body, self.seen.off_ground, &terrain),
        };
        let eating = self.vitals.use_progress(content).is_some();
        let task = match self.interaction.mining.is_busy() {
            true => Some(Task::Mining),
            false => eating.then_some(Task::Consuming),
        };
        let item = |index| self.inventory.stack(index).map(|stack| stack.item);
        Some(PlayerFrame {
            view: PlayerView {
                posture,
                sneaking: self.sneaking && !player.body.flying,
                held: [item(self.inventory.selected_index()), item(OFFHAND)],
                task,
            },
            feet: seat.map_or_else(|| player.feet(), |(feet, _)| feet),
            look: [self.camera.yaw, self.camera.pitch],
            seat_yaw: seat.map(|(_, yaw)| yaw),
            sway: self.seen.sway,
        })
    }

    /// Sitting in a boat, the feet follow it as drawn, so both move as one.
    pub(super) fn riding_place(&self) -> Option<(DVec3, f32)> {
        let mount = self.interaction.mount?;
        let entities = &self.view.world.entities;
        let pose = entities.pose(mount)?;
        let kind = self.info.content.entities.get(entities.kind(mount)?)?;
        let seat = kind.boat?.seat;
        Some((
            pose.position + DVec3::Y * seat,
            shortest_turn(0.0, pose.yaw),
        ))
    }
}

#[cfg(test)]
#[allow(clippy::unwrap_used)]
#[path = "seen_tests.rs"]
mod tests;
