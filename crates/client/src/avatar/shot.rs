//! The player in a capture: how they stand and what they hold, frozen after a short life.

use super::{Avatar, PlayerFrame};
use crate::camera::Camera;
use crate::seats::chair_seat;
use crate::view_camera::{ViewCamera, ViewMode};
use crate::world::ClientWorld;
use glam::DVec3;
use std::str::FromStr;
use strata_core::content::{Content, ItemId};
use strata_core::coords::BlockPos;
use strata_core::physics::EYE_HEIGHT;
use strata_core::shape::Shape;
use strata_protocol::{EntityAction, PlayerView, Posture, SeenWorn, Task};

/// What a capture shows of the player whose eyes are at its camera.
#[derive(Debug, Clone, Copy)]
pub struct PlayerShot {
    pub mode: ViewMode,
    pub pose: PlayerPose,
    pub held: [Option<ItemId>; 2],
    pub worn: SeenWorn,
    /// Blocks to the camera outside the first person.
    pub distance: f64,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum PlayerPose {
    #[default]
    Standing,
    Walking,
    Running,
    Sneaking,
    Jumping,
    Swimming,
    Climbing,
    Sitting,
    Lying,
    Riding,
    Mining,
    Eating,
    Drawing,
    Attacking,
    Hurt,
    Dead,
}

impl PlayerPose {
    pub const ALL: [(&'static str, PlayerPose); 16] = [
        ("standing", Self::Standing),
        ("walking", Self::Walking),
        ("running", Self::Running),
        ("sneaking", Self::Sneaking),
        ("jumping", Self::Jumping),
        ("swimming", Self::Swimming),
        ("climbing", Self::Climbing),
        ("sitting", Self::Sitting),
        ("lying", Self::Lying),
        ("riding", Self::Riding),
        ("mining", Self::Mining),
        ("eating", Self::Eating),
        ("drawing", Self::Drawing),
        ("attacking", Self::Attacking),
        ("hurt", Self::Hurt),
        ("dead", Self::Dead),
    ];

    /// Blocks per second, forwards and upwards.
    fn speed(self) -> (f64, f64) {
        match self {
            Self::Walking => (4.3, 0.0),
            Self::Running => (5.6, 0.0),
            Self::Sneaking => (1.3, 0.0),
            Self::Swimming => (2.0, 0.0),
            Self::Climbing => (0.0, 2.0),
            _ => (0.0, 0.0),
        }
    }

    fn posture(self) -> Posture {
        match self {
            Self::Jumping => Posture::Airborne,
            Self::Swimming => Posture::Swimming,
            Self::Climbing => Posture::Climbing,
            Self::Sitting => Posture::Sitting,
            Self::Lying => Posture::Lying,
            Self::Riding => Posture::Riding,
            _ => Posture::Standing,
        }
    }

    /// Something done, and the seconds before the capture.
    fn action(self) -> Option<(EntityAction, f32)> {
        match self {
            Self::Attacking => Some((EntityAction::Attack, 0.14)),
            Self::Hurt => Some((EntityAction::Hurt, 0.12)),
            Self::Dead => Some((EntityAction::Die, 1.2)),
            _ => None,
        }
    }
}

impl FromStr for PlayerPose {
    type Err = String;

    fn from_str(text: &str) -> Result<Self, String> {
        let found = Self::ALL.into_iter().find(|(name, _)| *name == text);
        found.map(|(_, pose)| pose).ok_or_else(|| {
            let names = Self::ALL.map(|(name, _)| name).join(", ");
            format!("unknown pose `{text}` (expected one of: {names})")
        })
    }
}

/// Seconds lived before the capture, by steps of a sixtieth: long enough to settle.
const LIFE: f32 = 1.7;
const STEP: f32 = 1.0 / 60.0;

impl PlayerShot {
    /// Where the capture is taken from.
    pub fn camera(&self, content: &Content, world: &ClientWorld, eyes: &Camera) -> Camera {
        let solids = |x, y, z| {
            let block = content.blocks.get(world.block_at(BlockPos::new(x, y, z)));
            match block {
                Some(block) if block.stops_camera => Shape::Full,
                Some(block) if block.solid => block.shape,
                _ => Shape::Empty,
            }
        };
        ViewCamera::settled(eyes, (self.mode, self.distance), &solids)
    }

    /// The player as they are when the capture is taken.
    pub fn avatar(&self, content: &Content, world: &ClientWorld, eyes: &Camera) -> Avatar {
        let below = (eyes.position - DVec3::Y).floor().as_ivec3();
        let seat = (self.pose == PlayerPose::Sitting)
            .then(|| chair_seat(content, world, BlockPos::new(below.x, below.y, below.z)))
            .flatten();
        let feet = seat.map_or(eyes.position - DVec3::Y * EYE_HEIGHT, |(feet, _)| feet);
        let task = match self.pose {
            PlayerPose::Mining => Some(Task::Mining),
            PlayerPose::Eating => Some(Task::Consuming),
            PlayerPose::Drawing => Some(Task::Drawing),
            _ => None,
        };
        let view = PlayerView {
            posture: self.pose.posture(),
            sneaking: self.pose == PlayerPose::Sneaking,
            held: self.held,
            task,
            worn: self.worn,
        };
        let (forward, up) = self.pose.speed();
        let velocity = eyes.flat_forward().as_dvec3() * forward + DVec3::Y * up;
        let mut avatar = Avatar::default();
        let steps = (LIFE / STEP) as u32;
        let mut action = self.pose.action();
        for left in (0..=steps).rev() {
            let left = left as f32 * STEP;
            let frame = PlayerFrame {
                view,
                feet: feet - velocity * f64::from(left),
                look: [eyes.yaw, eyes.pitch],
                seat_yaw: seat.map(|(_, yaw)| yaw),
                sway: true,
                tension: (self.pose == PlayerPose::Drawing).then_some(1.0),
            };
            avatar.advance(content, &frame, STEP);
            if let Some((done, _)) = action.take_if(|(_, before)| left <= *before) {
                avatar.act(content, done);
            }
        }
        avatar
    }
}
