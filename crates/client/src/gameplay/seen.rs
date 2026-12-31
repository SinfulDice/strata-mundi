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
use crate::view_camera::{ViewCamera, ViewMode, body_hides};
use crate::world::ClientWorld;
use glam::DVec3;
use strata_core::content::Content;
use strata_core::coords::BlockPos;
use strata_core::inventory::OFFHAND;
use strata_core::physics::EYE_HEIGHT;
use strata_core::shape::Shape;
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
    /// The camera is in the player's body, or nearly: it is not drawn.
    inside: bool,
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
            inside: true,
            off_ground: 0.0,
            swing: false,
            hurt: 0.0,
        }
    }

    /// The packs changed.
    pub fn use_content(&mut self) {
        self.avatar.forget_outfit();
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
                    | WorldAction::CancelUse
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
        let solids = |x, y, z| {
            let canvas = canvas_at(&self.info.content, &self.view.world, BlockPos::new(x, y, z));
            canvas.unwrap_or_else(|| strata_core::physics::Terrain::shape(&terrain, x, y, z))
        };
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
        let own_eyes = self.eyes();
        let hands = self.cinematic.is_none() && self.death.is_none() && self.aims_ahead();
        let avatar = &mut self.seen.avatar;
        avatar.advance(content, &frame, dt);
        let eyes = frame.feet + DVec3::Y * EYE_HEIGHT;
        let cell = eyes.floor().as_ivec3();
        let light = (self.view.world).light_at(BlockPos::new(cell.x, cell.y, cell.z));
        let level = graphics
            .held_light
            .level(held_level(&self.inventory, content));
        self.seen.inside = body_hides(&self.seen.camera, &own_eyes, frame.feet, self.seen.inside);
        let around = Surroundings {
            content,
            camera: &self.seen.camera,
            light,
            hand_light: f32::from(level),
            equipment: graphics.worn_equipment,
            body: !self.seen.inside,
            hands,
        };
        self.seen.avatar.show(&around, renderer);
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
            Some(_) if player.is_mounted() => Posture::Riding,
            Some(_) => Posture::Sitting,
            None => posture_of(&player.body, self.seen.off_ground, &terrain),
        };
        let eating = self.vitals.use_progress(content).is_some();
        let tension = self.tension(content);
        let task = match self.interaction.mining.is_busy() {
            true => Some(Task::Mining),
            false if tension.is_some() => Some(Task::Drawing),
            false => eating.then_some(Task::Consuming),
        };
        let item = |index| self.inventory.stack(index).map(|stack| stack.item);
        let eyes = self.eyes();
        Some(PlayerFrame {
            view: PlayerView {
                posture,
                sneaking: self.sneaking && !player.body.flying,
                held: [item(self.inventory.selected_index()), item(OFFHAND)],
                task,
                worn: self.inventory.seen_worn(content),
            },
            feet: seat.map_or_else(|| player.feet(), |(feet, _)| feet),
            look: [eyes.yaw, eyes.pitch],
            seat_yaw: seat.map(|(_, yaw)| yaw),
            sway: self.seen.sway,
            tension,
        })
    }

    /// Sitting in a boat, the feet follow it as drawn, so both move as one.
    pub(super) fn riding_place(&self) -> Option<(DVec3, f32)> {
        let player = self.player.as_ref()?;
        if let Some((_, yaw)) = player.mount_place() {
            return Some((player.feet(), shortest_turn(0.0, yaw)));
        }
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

/// What stops the camera but not the player (a tent).
fn canvas_at(content: &Content, world: &ClientWorld, at: BlockPos) -> Option<Shape> {
    let block = content.blocks.get(world.block_at(at))?;
    block.stops_camera.then_some(Shape::Full)
}

#[cfg(test)]
#[allow(clippy::unwrap_used)]
#[path = "seen_tests.rs"]
pub(super) mod tests;
