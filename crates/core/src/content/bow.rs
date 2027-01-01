//! What is drawn, then let go (`bow` of an item), and what it shoots (`ammo` of another).

use super::registry::{EntityTypeId, ItemId, Registry, TextureId};
use super::{Content, EntityType, Item, ItemTags, Sounds, TICKS_PER_SECOND, TextureLibrary};
use crate::id::Identifier;
use crate::pack::PackError;
use serde::Deserialize;
use std::collections::BTreeMap;
use std::path::Path;

/// Pictures of a bow being drawn, at most.
const MAX_FRAMES: usize = 8;
const MAX_DAMAGE: f32 = 1000.0;

#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(rename = "Bow", deny_unknown_fields)]
pub struct BowDef {
    /// The item tag it shoots.
    pub ammo: Identifier,
    /// Seconds to draw it fully.
    pub draw: f32,
    /// Fully drawn; the damage of the ammunition is added.
    pub damage: f32,
    /// Blocks per second, fully drawn.
    pub speed: f64,
    /// Drawn less than this share, it shoots nothing.
    #[serde(default = "least")]
    pub least: f32,
    /// How far off it may shoot when hardly drawn, in degrees; straight once fully drawn.
    #[serde(default)]
    pub spread: f32,
    /// Share of the walking speed kept while drawing it.
    #[serde(default = "pace")]
    pub pace: f32,
    /// Its pictures in hand, from the first pull to fully drawn.
    #[serde(default)]
    pub frames: Vec<Identifier>,
    /// Heard when it starts to be drawn, and when it shoots.
    #[serde(default)]
    pub draw_sound: Option<Identifier>,
    #[serde(default)]
    pub shot_sound: Option<Identifier>,
}

fn least() -> f32 {
    0.2
}

fn pace() -> f32 {
    0.4
}

/// `ammo` of an item: what a bow makes of it.
#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(rename = "Ammo", deny_unknown_fields)]
pub struct AmmoDef {
    /// An entity with a `projectile`.
    pub projectile: Identifier,
    /// Added to the damage of the bow, by the share it is drawn.
    #[serde(default)]
    pub damage: f32,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Bow {
    pub def: BowDef,
    pub frames: Vec<TextureId>,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Ammo {
    pub projectile: EntityTypeId,
    pub damage: f32,
}

impl BowDef {
    /// Ticks to draw it fully.
    pub fn ticks(&self) -> u16 {
        ((self.draw * TICKS_PER_SECOND as f32).round() as u16).max(1)
    }

    /// The share of its strength after `drawn` of the whole time (0 to 1): slow at first.
    pub fn strength(&self, drawn: f32) -> f32 {
        let drawn = drawn.clamp(0.0, 1.0);
        (drawn * drawn + drawn * 2.0) / 3.0
    }

    /// Its strength if let go now; `None` when it is not drawn enough.
    pub fn shot(&self, drawn: f32) -> Option<f32> {
        (drawn >= self.least).then(|| self.strength(drawn))
    }

    fn is_right(&self) -> bool {
        (0.05..=60.0).contains(&self.draw)
            && (0.0..=MAX_DAMAGE).contains(&self.damage)
            && (1.0..=100.0).contains(&self.speed)
            && (0.0..=1.0).contains(&self.least)
            && (0.0..=90.0).contains(&self.spread)
            && (0.1..=1.0).contains(&self.pace)
            && self.frames.len() <= MAX_FRAMES
    }

    pub(super) fn resolve(
        self,
        textures: &TextureLibrary,
        source: &Path,
        errors: &mut Vec<PackError>,
    ) -> Option<Bow> {
        if !self.is_right() {
            errors.push(PackError::invalid(
                source,
                "bow: draw from 0.05 to 60 seconds, damage from 0 to 1000, speed from 1 to 100, \
                 least from 0 to 1, spread from 0 to 90 degrees, pace from 0.1 to 1, 8 frames \
                 at most",
            ));
            return None;
        }
        let mut frames = Vec::new();
        for frame in &self.frames {
            let found = textures.layer(frame);
            if found.is_none() {
                let message = format!("bow: unknown texture `{frame}`");
                errors.push(PackError::invalid(source, message));
            }
            frames.extend(found);
        }
        Some(Bow { def: self, frames })
    }
}

impl Content {
    /// What each bow of the packs shoots.
    pub fn quivers(&self) -> BTreeMap<ItemId, Vec<ItemId>> {
        let is_ammo = |item: &ItemId| self.items.get(*item).is_some_and(|i| i.ammo.is_some());
        (self.items.iter())
            .filter_map(|(key, _, item)| {
                let listed = self
                    .tags
                    .get(&item.bow.as_ref()?.def.ammo)
                    .unwrap_or_default();
                Some((key, listed.iter().copied().filter(is_ammo).collect()))
            })
            .collect()
    }
}

/// Names a bow gives that are only known once everything is loaded.
pub(super) fn check_bows(
    items: &Registry<ItemId, Item>,
    (tags, sounds): (&ItemTags, &Sounds),
    errors: &mut Vec<PackError>,
) {
    let bows = (items.iter()).filter_map(|(_, id, item)| Some((id, &item.bow.as_ref()?.def)));
    for (id, bow) in bows {
        let source = Path::new("items").join(id.to_string());
        let mut tell = |message| errors.push(PackError::invalid(&source, message));
        if tags.get(&bow.ammo).is_none() {
            tell(format!("bow: unknown item tag `{}`", bow.ammo));
        }
        let heard = [&bow.draw_sound, &bow.shot_sound].into_iter().flatten();
        for sound in heard.filter(|sound| sounds.registry.key(sound).is_none()) {
            tell(format!("bow: unknown sound `{sound}`"));
        }
    }
}

impl Bow {
    /// Which of its pictures shows once drawn by this share.
    pub fn frame(&self, drawn: f32) -> Option<usize> {
        let last = self.frames.len().checked_sub(1)?;
        Some(((drawn.clamp(0.0, 1.0) * last as f32).floor() as usize).min(last))
    }
}

impl AmmoDef {
    pub(super) fn resolve(
        &self,
        entities: &Registry<EntityTypeId, EntityType>,
        source: &Path,
        errors: &mut Vec<PackError>,
    ) -> Option<Ammo> {
        let found = (entities.key(&self.projectile))
            .filter(|&kind| (entities.get(kind)).is_some_and(|entity| entity.projectile.is_some()));
        let sound = (0.0..=MAX_DAMAGE).contains(&self.damage);
        if found.is_none() || !sound {
            let message = format!(
                "ammo: `{}` must be a projectile, damage from 0 to 1000",
                self.projectile
            );
            errors.push(PackError::invalid(source, message));
        }
        let projectile = found.filter(|_| sound)?;
        Some(Ammo {
            projectile,
            damage: self.damage,
        })
    }
}

#[cfg(test)]
#[allow(clippy::unwrap_used)]
mod tests {
    use super::*;

    fn bow(least: f32) -> BowDef {
        let text = format!(
            "Bow(ammo: \"strata:arrows\", draw: 1.0, damage: 6.0, speed: 40.0, least: {least:?})"
        );
        ron::from_str(&text).unwrap()
    }

    #[test]
    fn it_gains_strength_as_it_is_drawn() {
        let bow = bow(0.2);
        assert_eq!(bow.ticks(), 20);
        assert_eq!(bow.shot(0.1), None);
        assert_eq!(bow.shot(1.0), Some(1.0));
        assert_eq!(bow.shot(9.0), Some(1.0));
        let half = bow.shot(0.5).unwrap();
        assert!((0.3..0.5).contains(&half), "{half}");
    }

    #[test]
    fn its_pictures_follow_the_string() {
        let def = bow(0.2);
        let frames = [1, 2, 3].map(TextureId).to_vec();
        let drawn = Bow { def, frames };
        let seen = [0.0, 0.4, 0.5, 0.9, 1.0].map(|share| drawn.frame(share).unwrap());
        assert_eq!(seen, [0, 0, 1, 1, 2]);
        let plain = Bow {
            frames: Vec::new(),
            ..drawn
        };
        assert_eq!(plain.frame(1.0), None);
    }

    #[test]
    fn wrong_values_are_told() {
        let mut errors = Vec::new();
        let library = TextureLibrary {
            images: Registry::default(),
            extra: Vec::new(),
            layouts: Vec::new(),
            resolution: 16,
        };
        let source = Path::new("items/bow.ron");
        assert!(bow(3.0).resolve(&library, source, &mut errors).is_none());
        assert_eq!(errors.len(), 1);
    }

    #[test]
    fn names_nothing_bears_are_told() {
        let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../assets/packs");
        let packs = crate::pack::PackSet::discover(&dir, &mut Vec::new());
        let (mut content, _) = Content::load(&packs, &Default::default());
        let key = (content.items.key(&"strata:bow".parse().unwrap())).unwrap();
        let mut told = |edit: fn(&mut BowDef)| {
            let item = content.items.get_mut(key).unwrap();
            edit(&mut item.bow.as_mut().unwrap().def);
            let mut errors = Vec::new();
            check_bows(
                &content.items,
                (&content.tags, &content.sounds),
                &mut errors,
            );
            errors.len()
        };
        assert_eq!(told(|_| {}), 0);
        assert_eq!(told(|bow| bow.ammo = "strata:nothing".parse().unwrap()), 1);
        assert_eq!(told(|bow| bow.draw_sound = "strata:hush".parse().ok()), 2);
        assert_eq!(told(|bow| bow.shot_sound = "strata:hush".parse().ok()), 3);
    }
}
