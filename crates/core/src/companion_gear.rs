//! What a creature gets from what it wears: the base of each piece (`harnesses/`), then the
//! upgrades put in it at the anvil (`upgrades/`), the strongest of each kind only. What a
//! species wears is in `entities/` for a mount, in `livestock/` for a companion.

use crate::content::{Content, EntityType, EntityTypeId, ItemId};
use crate::harness::Harnesses;
use crate::id::Identifier;
use crate::inventory::ItemStack;
use crate::livestock::Livestock;
use crate::mind::{Brick, Mind, Who};
use crate::upgrade::{Effect, StatOp, Upgrades, installed, strongest_bricks};
use serde::{Deserialize, Serialize};

/// A stat of a creature its equipment changes (`item_stats/companion_<name>.ron`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CreatureStat {
    Protection,
    Health,
    Speed,
    Damage,
    /// How long the effects it gives last.
    Healing,
    /// How long it draws foes on itself.
    Taunt,
    /// How far it fetches things.
    Range,
    /// Light added to that of a species which glows.
    Glow,
}

const STATS: usize = 8;

impl CreatureStat {
    fn of(stat: &Identifier) -> Option<Self> {
        if stat.namespace() != "strata" {
            return None;
        }
        Some(match stat.name() {
            "companion_protection" => Self::Protection,
            "companion_health" => Self::Health,
            "companion_speed" => Self::Speed,
            "companion_damage" => Self::Damage,
            "companion_healing" => Self::Healing,
            "companion_taunt" => Self::Taunt,
            "companion_range" => Self::Range,
            "companion_glow" => Self::Glow,
            _ => return None,
        })
    }
}

/// Added first, then multiplied.
#[derive(Debug, Clone, Copy, PartialEq)]
struct Change {
    add: f32,
    times: f32,
}

/// All that what it wears changes in a creature.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct GearBonus([Change; STATS]);

impl Default for GearBonus {
    fn default() -> Self {
        Self(
            [Change {
                add: 0.0,
                times: 1.0,
            }; STATS],
        )
    }
}

impl GearBonus {
    pub fn of<'a>(
        worn: impl Iterator<Item = &'a ItemStack>,
        harnesses: &Harnesses,
        upgrades: &Upgrades,
    ) -> Self {
        let mut bonus = Self::default();
        let (mut base, mut added) = (Vec::new(), Vec::new());
        for stack in worn {
            let Some(piece) = harnesses.get(&stack.item) else {
                continue;
            };
            bonus.0[CreatureStat::Protection as usize].add += f32::from(piece.protection);
            base.extend(piece.effects.iter().cloned());
            for (id, level) in installed(stack) {
                let levels = upgrades.get(&id).map_or(&[][..], |upgrade| &upgrade.levels);
                let level = usize::from(level).min(levels.len());
                let held = level.checked_sub(1).and_then(|at| levels.get(at));
                added.extend(held.into_iter().flat_map(|level| level.effects.clone()));
            }
        }
        // A piece is what it is: its upgrades come on top.
        for effect in strongest_bricks(base)
            .into_iter()
            .chain(strongest_bricks(added))
        {
            bonus.apply(&effect);
        }
        bonus
    }

    fn apply(&mut self, effect: &Effect) {
        let Effect::Stat { stat, op, value } = effect else {
            return;
        };
        let Some(stat) = CreatureStat::of(stat) else {
            return;
        };
        let change = &mut self.0[stat as usize];
        match op {
            StatOp::Add => change.add += value,
            StatOp::Percent => change.times = op.apply(change.times, *value),
        }
    }

    pub fn on(&self, stat: CreatureStat, base: f32) -> f32 {
        let change = self.0[stat as usize];
        ((base + change.add) * change.times).max(0.0)
    }

    pub fn protection(&self) -> u16 {
        self.on(CreatureStat::Protection, 0.0).round() as u16
    }

    /// Light its species does not give by itself: none for one that does not glow.
    pub fn glow(&self, base: u8) -> u8 {
        match base {
            0 => 0,
            _ => (self.on(CreatureStat::Glow, f32::from(base)).round() as u8).min(15),
        }
    }
}

/// What a companion does for its owner, with a number the player may find out.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum Deed {
    /// Health of its strongest blow.
    Strikes,
    /// Seconds of the effect it gives.
    Heals,
    /// Seconds it draws foes on itself.
    Taunts,
    /// Blocks it goes to fetch things.
    Fetches,
    /// Light, 0 to 15.
    Shines,
}

impl Deed {
    pub const ALL: [Self; 5] = [
        Self::Strikes,
        Self::Heals,
        Self::Taunts,
        Self::Fetches,
        Self::Shines,
    ];

    /// In translation keys.
    pub fn name(self) -> &'static str {
        match self {
            Self::Strikes => "strikes",
            Self::Heals => "heals",
            Self::Taunts => "taunts",
            Self::Fetches => "fetches",
            Self::Shines => "shines",
        }
    }

    fn stat(self) -> CreatureStat {
        match self {
            Self::Strikes => CreatureStat::Damage,
            Self::Heals => CreatureStat::Healing,
            Self::Taunts => CreatureStat::Taunt,
            Self::Fetches => CreatureStat::Range,
            Self::Shines => CreatureStat::Glow,
        }
    }

    /// Its value for a species, with what one wears; `None` if it does no such thing.
    pub fn value(self, species: &EntityType, bonus: &GearBonus) -> Option<f32> {
        if self == Self::Shines {
            return (species.glow > 0).then(|| f32::from(bonus.glow(species.glow)));
        }
        let base = self.base(species.mind.as_deref()?)?;
        Some(bonus.on(self.stat(), base))
    }

    fn base(self, mind: &Mind) -> Option<f32> {
        let bricks = mind.behaviors.iter().map(|(_, behavior)| &behavior.does);
        let values = bricks.filter_map(|brick| match (self, brick) {
            (Self::Strikes, Brick::Strike(blow)) if blow.whom.contains(&Who::Foe) => {
                Some(blow.damage)
            }
            (Self::Strikes, Brick::Pounce(leap)) if leap.whom.contains(&Who::Foe) => {
                Some(leap.damage)
            }
            (Self::Strikes, Brick::Shoot(shot)) if shot.whom.contains(&Who::Foe) => {
                Some(shot.damage)
            }
            (Self::Heals, Brick::Bless(bless)) => Some(bless.seconds),
            (Self::Taunts, Brick::Taunt(taunt)) => Some(taunt.seconds),
            (Self::Fetches, Brick::Fetch(fetch)) => Some(fetch.range as f32),
            _ => None,
        });
        values.max_by(f32::total_cmp)
    }
}

/// The places of what a species wears, as a mount or as a companion.
pub fn places_of<'a>(
    species: Option<&'a EntityType>,
    raised: Option<&'a Livestock>,
) -> &'a [Identifier] {
    let mount = species.and_then(|species| species.mount.as_ref());
    if let Some(mount) = mount.filter(|mount| !mount.places.is_empty()) {
        return &mount.places;
    }
    let taming = raised.and_then(|raised| raised.taming.as_ref());
    let companion = taming.and_then(|taming| taming.companion.as_ref());
    companion.map_or(&[], |companion| &companion.wears)
}

impl Content {
    pub fn places_of(&self, kind: EntityTypeId) -> &[Identifier] {
        places_of(self.entities.get(kind), self.livestock.get(&kind))
    }

    /// « Worn by: Horse », whatever is known of the item: else nobody would find out.
    pub(crate) fn wearers_line(&self, item: ItemId, language: &str) -> Option<String> {
        let place = &self.harnesses.get(&item)?.place;
        let species: Vec<String> = (self.entities.iter())
            .filter(|(kind, _, _)| self.places_of(*kind).contains(place))
            .map(|(_, id, _)| (self.translations).text(language, &id.translation_key("entity")))
            .collect();
        let args = [("species", species.join(", "))];
        let line = || (self.translations).text_with(language, "tending-harness-line", &args);
        (!species.is_empty()).then(line)
    }

    /// « On it: +10 protection, +4 health ».
    pub(crate) fn harness_line(&self, item: ItemId, language: &str) -> Option<String> {
        let piece = self.harnesses.get(&item)?;
        let protection = (piece.protection > 0).then(|| Effect::Stat {
            stat: Identifier::builtin("strata", "companion_protection"),
            op: StatOp::Add,
            value: f32::from(piece.protection),
        });
        let effects: Vec<String> = (protection.iter().chain(&piece.effects))
            .map(|effect| self.effect_text(effect, language))
            .collect();
        let args = [("effects", effects.join(", "))];
        let line = || (self.translations).text_with(language, "gear-companion-line", &args);
        (!effects.is_empty()).then(line)
    }
}

#[cfg(test)]
#[allow(clippy::unwrap_used)]
#[path = "companion_gear_tests.rs"]
mod tests;
