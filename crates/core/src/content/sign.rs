//! What creatures show of what they do: a sound and a few particles, by deed (`signs` in
//! `entities/<name>.ron`).

use super::block_load::Presented;
use super::particle::MAX_BURST;
use super::registry::{ParticleId, SoundId};
use crate::id::Identifier;
use crate::pack::PackError;
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use std::path::Path;

/// Something an entity does, to be shown.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub enum EntityAction {
    Attack,
    /// It draws its bow; its `Attack` is the shot.
    Draw,
    Hurt,
    /// Dead: the client shows its end, then forgets it. `EntityRemoved` may follow at
    /// once, without cutting it short.
    Die,
    Eat,
    /// It looks for a mate; again and again while it does.
    Love,
    Born,
    /// Its fleece came off.
    Shear,
    Milk,
    Dye,
    /// It leaves an egg or the like behind.
    Lay,
    /// It took an owner.
    Tame,
    /// It did good to someone.
    Help,
    /// It draws foes on itself.
    Taunt,
    /// It is on fire; again and again while it is.
    Burn,
    /// It strikes a door to break it down.
    Batter,
    /// It fills with air before it bursts; again and again while it does.
    Swell,
    /// A noise it goes after.
    Hear,
    Burst,
    /// Now and then, for nothing; the client's own.
    Murmur,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename = "Sign", deny_unknown_fields)]
pub struct SignDef {
    #[serde(default)]
    pub sound: Option<Identifier>,
    #[serde(default)]
    pub particle: Option<Identifier>,
    /// How many particles.
    #[serde(default = "one")]
    pub count: u16,
}

fn one() -> u16 {
    1
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Sign {
    pub sound: Option<SoundId>,
    pub particle: Option<ParticleId>,
    pub count: u16,
}

pub type Signs = BTreeMap<EntityAction, Sign>;

pub(super) fn resolve_signs(
    signs: BTreeMap<EntityAction, SignDef>,
    presented: &Presented<'_>,
    source: &Path,
    errors: &mut Vec<PackError>,
) -> Signs {
    let mut unknown = |what: &str, id: &Identifier| {
        errors.push(PackError::invalid(source, format!("unknown {what} `{id}`")));
    };
    (signs.into_iter())
        .map(|(action, def)| {
            let sound = def.sound.as_ref().and_then(|id| {
                let found = presented.sounds.registry.key(id);
                if found.is_none() {
                    unknown("sound", id);
                }
                found
            });
            let particle = def.particle.as_ref().and_then(|id| {
                let found = presented.particles.registry.key(id);
                if found.is_none() {
                    unknown("particle", id);
                }
                found
            });
            let count = def.count.min(MAX_BURST);
            let sign = Sign {
                sound,
                particle,
                count,
            };
            (action, sign)
        })
        .collect()
}
