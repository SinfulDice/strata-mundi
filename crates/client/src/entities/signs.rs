//! What creatures show of what they do (`signs` of their species): sounds and particles,
//! and the voice they raise now and then.

use super::ClientEntities;
use crate::audio::{Audio, Cue};
use crate::particles::ParticleSystem;
use glam::DVec3;
use strata_core::content::{Content, EntityTypeId, Sign};
use strata_core::rng::Rng;
use strata_core::survival::engine;
use strata_protocol::{EntityAction, NetEntity};

/// Seconds between two murmurs of a creature.
const QUIET: (f32, f32) = (12.0, 45.0);
/// Seconds between two particles of an effect a creature bears.
pub(super) const EFFECTS_EVERY: f64 = 0.35;
/// Signs waiting for a frame to be shown, at most.
const MAX_WAITING: usize = 64;
/// Puffs of an explosion per block of its reach.
const SMOKE: f64 = 9.0;

/// One to show, on a body of this width and height.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Shown {
    pub of: Cause,
    pub feet: DVec3,
    pub size: (f64, f64),
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Cause {
    Explosion,
    Did(EntityTypeId, EntityAction),
    /// An effect on this species (place among `Survival::effects`).
    Bears(EntityTypeId, u8),
}

/// When a creature will be heard next.
#[derive(Debug, Clone)]
pub(super) struct Voice {
    rng: Rng,
    seconds: f64,
}

impl Voice {
    pub fn new(id: NetEntity) -> Self {
        let mut rng = Rng::new(id.0 ^ 0x40C0);
        let seconds = f64::from(rng.range(QUIET));
        Self { rng, seconds }
    }

    /// Whether it murmurs now.
    pub fn speaks(&mut self, seconds: f64) -> bool {
        self.seconds -= seconds;
        let speaks = self.seconds <= 0.0;
        if speaks {
            self.seconds = f64::from(self.rng.range(QUIET));
        }
        speaks
    }
}

impl ClientEntities {
    /// Its size is that of its model until `take_signs` knows the species.
    pub(super) fn sign(&mut self, id: NetEntity, action: EntityAction) {
        self.show(id, |kind| Cause::Did(kind, action));
    }

    pub(super) fn show(&mut self, id: NetEntity, cause: impl Fn(EntityTypeId) -> Cause) {
        let scale = f64::from(self.scale(id));
        if let Some(entity) = self.entities.get(&id)
            && self.signs.len() < MAX_WAITING
        {
            let shown = Shown {
                of: cause(entity.kind),
                feet: entity.pose().position,
                size: (scale, scale),
            };
            self.signs.push(shown);
        }
    }

    /// Something blew up at `at`, felt `reach` blocks around.
    pub fn explode(&mut self, at: DVec3, reach: f64) {
        if at.is_finite() && reach.is_finite() && self.signs.len() < MAX_WAITING {
            self.signs.push(Shown {
                of: Cause::Explosion,
                feet: at - DVec3::Y * reach * 0.4,
                size: (reach, reach * 0.6),
            });
        }
    }

    /// Those since the last frame that mean something in `content`.
    pub fn take_signs(&mut self, content: &Content) -> Vec<(Sign, Shown)> {
        let signs = std::mem::take(&mut self.signs);
        (signs.into_iter())
            .filter_map(|shown| {
                let (kind, sign) = match shown.of {
                    Cause::Explosion => return Some((blast_sign(content, shown.size.0), shown)),
                    Cause::Did(kind, action) => {
                        (kind, *content.entities.get(kind)?.signs.get(&action)?)
                    }
                    Cause::Bears(kind, effect) => (kind, effect_sign(content, effect)?),
                };
                let species = content.entities.get(kind)?;
                let (width, height) = shown.size;
                let size = (species.size.width * width, species.size.height * height);
                Some((sign, Shown { size, ..shown }))
            })
            .collect()
    }
}

fn effect_sign(content: &Content, effect: u8) -> Option<Sign> {
    let mut effects = content.survival.effects.values();
    let sign = effects.nth(usize::from(effect))?.sign.as_ref()?;
    Some(Sign {
        sound: None,
        particle: Some(content.particles.key(sign)?),
        count: 1,
    })
}

/// The larger, the more smoke.
fn blast_sign(content: &Content, reach: f64) -> Sign {
    Sign {
        sound: content.sounds.registry.key(&engine("explosion")),
        particle: content.particles.key(&engine("blast_smoke")),
        count: (reach * SMOKE) as u16,
    }
}

/// Plays and draws what creatures did since the last frame.
pub fn show_signs(signs: &[(Sign, Shown)], particles: &mut ParticleSystem, audio: &mut Audio) {
    particles.show_signs(signs);
    for (sign, shown) in signs {
        if let Some(sound) = sign.sound {
            audio.play(Cue {
                sound,
                at: shown.feet + DVec3::Y * shown.size.1 * 0.8,
                subtitled: true,
            });
        }
    }
}
