use super::{Entity, Rearing};
use crate::game::{Detail, Fuse, Tack, Tether};
use crate::save::{SavedData, SavedValue};
use glam::{DVec2, DVec3};
use strata_core::content::{EntityTypeId, ItemId};
use strata_core::id::Identifier;
use strata_core::physics::Handling;
use strata_core::survival::engine;
use strata_protocol::{Looks, Posture};

/// A living creature: its species and what is its own. Where it is and what it withstands
/// are in the `Body`, `Health` and `StatusEffects` of the same entity.
#[derive(Debug, Clone)]
pub struct Mob {
    pub kind: EntityTypeId,
    /// Where its body faces, in radians.
    pub yaw: f32,
    /// Its size over that of its species (`Game::resize_mob` changes its box with it).
    pub scale: f32,
    /// The size it takes as soon as there is room.
    pub growing: Option<f32>,
    /// Ticks lived.
    pub age: u32,
    /// Ticks without what it breathes.
    pub breathless: u32,
    /// When the last noise it went after was made.
    pub followed: Option<u64>,
    /// The last time the sun set it on fire.
    pub sun: Option<Sunburn>,
    /// Until this tick, a fire that is not the sun's burns it.
    pub lit_until: u64,
    /// What harms it where it is.
    pub peril: Option<Peril>,
    /// Everything around it is loaded: it lives this tick.
    pub awake: bool,
    /// Blocks fallen when it landed during this tick.
    pub fallen: f64,
    /// Ticks since it last stood on something.
    pub off_ground: u8,
    pub posture: Posture,
    /// Tick of the player's last blow.
    pub struck: Option<u64>,
    /// Tick of the last blow of a creature the player owns.
    pub bitten: Option<u64>,
    /// What the weapon of that blow adds to the chance of its head, 0 to 1.
    pub beheading: f64,
    /// Kept with it in the save, whoever reads it: its owner, its name…
    pub data: SavedData,
    pub rearing: Rearing,
    pub tether: Option<Tether>,
    /// Ridden, it goes by their inputs and not by its mind.
    pub rider: Option<Rider>,
    pub tack: Tack,
    /// Worn since it appeared; also in `data`, by name.
    pub helmet: Option<ItemId>,
    /// It leaves its prey alone until this age.
    pub sated_until: u32,
    pub detail: Detail,
    /// Where it was and how fast when it last came to rest: as long as nothing stirs it,
    /// its body needs no physics.
    pub rest: Option<(DVec3, DVec3)>,
    pub dormant: bool,
    pub fuse: Fuse,
    /// Nothing around it did anything to it when it was last looked at.
    pub harmless: bool,
    /// Where its species lives, when it was last looked at.
    pub at_home: bool,
    /// Effects that show (`Looks::effects`).
    pub bears: [Option<u8>; Looks::EFFECTS],
    /// What the client last knew of it; nothing while it is out of range.
    pub shown: Option<Shown>,
}

/// What in `Mob::data` says that someone cares about it.
const KEPT_BY: [&str; 3] = ["strata:name", "strata:owner", "strata:persistent"];

impl Mob {
    /// It never vanishes and does not count among the wild ones: named, tamed, or marked so.
    pub fn is_kept(&self) -> bool {
        let kept = |key: &Identifier| {
            KEPT_BY
                .iter()
                .any(|by| by.split_once(':') == Some((key.namespace(), key.name())))
        };
        self.data.0.keys().any(kept)
    }

    /// The name its owner has in the save.
    pub fn owner(&self) -> Option<&str> {
        match self.data.0.get(&engine("owner")) {
            Some(SavedValue::Text(name)) => Some(name),
            _ => None,
        }
    }

    pub fn keep(&mut self) {
        (self.data.0).insert(engine("persistent"), SavedValue::Int(1));
    }
}

/// Who rides a creature, and how it goes under them.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Rider {
    pub entity: Entity,
    pub handling: Handling,
    /// Ticks they have held the jump.
    pub charge: u8,
    /// Ticks at full speed in a row.
    pub gallop: u8,
    /// It made its highest jump.
    pub leapt: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Sunburn {
    pub tick: u64,
    /// Someone laid what it last stood on.
    pub on_built: bool,
    /// Its fire killed it.
    pub fatal: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Peril {
    /// A block it touches hurts it.
    Burnt,
    /// It burns until it finds water.
    OnFire,
    Breathless,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Shown {
    pub position: DVec3,
    pub yaw: f32,
    /// Yaw and pitch, once it looked elsewhere than ahead.
    pub look: Option<[f32; 2]>,
    pub posture: Posture,
    pub scale: f32,
    pub looks: Looks,
}

/// What a creature wants for the ticks to come, until its mind changes it. The physics
/// does what it can of it.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct MoveIntent {
    /// Where to go in the world (x, z); its length is the share of the full speed, 1 at
    /// most. Zero stands still.
    pub heading: DVec2,
    /// At the running speed of its species.
    pub run: bool,
    /// Swimmers and flyers: up (1) or down (-1). Flying down to the ground lands, up takes
    /// off. Others in a liquid: up swims, whether they float by themselves or not.
    pub rise: f32,
    /// Jumps as soon as it stands on something. A step of one block needs no asking.
    pub jump: bool,
    /// Where it looks: yaw in the world and pitch, in radians. Ahead without it.
    pub look: Option<[f32; 2]>,
    /// Sitting or lying down, while it stands still on the ground.
    pub rest: Option<Posture>,
}
