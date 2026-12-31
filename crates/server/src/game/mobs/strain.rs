//! What a creature is born with (`Hides`, `Traits`): drawn in the wild, passed on, saved,
//! and found out by riding it.

use super::Game;
use crate::ecs::{Entity, Mob, Rearing};
use crate::save::{SavedData, SavedValue};
use strata_core::content::EntityTypeId;
use strata_core::livestock::Gifts;
use strata_core::rng::Rng;
use strata_core::survival::{Health, engine};

const GIFTS: &str = "gifts";
const HIDE: &str = "hide";
/// Gifts are saved in parts of this.
const PRECISION: f32 = 10_000.0;
/// What is known of one: a bit for each of its traits and deeds.
const KNOWN: [(&str, u8); 8] = [
    ("known_speed", Rearing::SPEED),
    ("known_jump", Rearing::JUMP),
    ("known_health", Rearing::HEALTH),
    ("known_strikes", Rearing::STRIKES),
    ("known_heals", Rearing::HEALS),
    ("known_taunts", Rearing::TAUNTS),
    ("known_fetches", Rearing::FETCHES),
    ("known_shines", Rearing::SHINES),
];

impl Game {
    /// One of the wild.
    pub(super) fn born_wild(&self, entity: Entity, kind: EntityTypeId) -> Rearing {
        let Some(livestock) = self.rules.husbandry.livestock(kind) else {
            return Rearing::default();
        };
        let chance = |salt| self.chance(entity, salt);
        Rearing {
            coat: (livestock.coat.as_ref()).map(|coat| coat.natural(&mut chance(14))),
            hide: (livestock.hides.as_ref()).map(|hides| hides.natural(&mut chance(18))),
            gifts: (livestock.traits.as_ref()).map(|traits| traits.natural(&mut chance(19))),
            ..Rearing::default()
        }
    }

    /// What a young takes from its parents.
    pub(super) fn inherit(&mut self, born: Entity, (one, other): (Rearing, Rearing)) {
        let mut rng: Rng = self.chance(born, 11);
        let Some(kind) = self.livestock_of(born) else {
            return;
        };
        let coat = (kind.coat.as_ref().zip(one.coat.zip(other.coat)))
            .map(|(coat, parents)| coat.inherited(parents, &mut rng));
        let hide = (kind.hides.as_ref().zip(one.hide.zip(other.hide)))
            .map(|(hides, parents)| hides.inherited(parents, &mut rng));
        let gifts = (kind.traits.as_ref().zip(one.gifts.zip(other.gifts)))
            .map(|(traits, parents)| traits.inherited(parents, &mut rng));
        if let Some(rearing) = self.rearing_mut(born) {
            (rearing.coat, rearing.hide, rearing.gifts) = (coat, hide, gifts);
        }
        self.fit_health(born);
    }

    /// Its own part of the speed, the jump and the health of its species.
    pub(in crate::game) fn trait_factors(&self, entity: Entity) -> [f64; 3] {
        let traits = (self.livestock_of(entity)).and_then(|kind| kind.traits.as_ref());
        let gifts = self.rearing(entity).and_then(|rearing| rearing.gifts);
        traits.zip(gifts).map_or([1.0; 3], |(traits, gifts)| {
            [
                traits.speed(&gifts),
                traits.jump(&gifts),
                traits.health(&gifts),
            ]
        })
    }

    /// All its health, with what it was born with and what it wears.
    pub(super) fn fit_health(&mut self, entity: Entity) {
        if let Some(most) = self.full_health(entity) {
            self.ecs.healths.insert(entity, Health::full(most));
        }
    }

    /// Speed in blocks per second, jump in blocks, health: those one has found out.
    pub(super) fn known_traits(&self, entity: Entity) -> [Option<f32>; 3] {
        let Some((mob, handling)) = (self.ecs.mobs.get(entity)).zip(self.handling_of(entity))
        else {
            return [None; 3];
        };
        let all = !self.discovery().stats;
        let known = |bit| all || mob.rearing.known & bit != 0;
        let health = self.ecs.healths.get(entity).map(|health| health.max);
        [
            known(Rearing::SPEED).then_some(handling.speed as f32),
            known(Rearing::JUMP).then_some(handling.jump as f32),
            health.filter(|_| known(Rearing::HEALTH)),
        ]
    }

    /// Told once, unless everything is known from the start.
    pub(in crate::game) fn find_out(&mut self, entity: Entity, bit: u8) {
        let hidden = self.discovery().stats;
        let varies = (self.livestock_of(entity)).is_some_and(|kind| kind.traits.is_some());
        let Some(rearing) = self.rearing_mut(entity).filter(|_| varies) else {
            return;
        };
        if rearing.known & bit != 0 {
            return;
        }
        rearing.known |= bit;
        let key = match bit {
            Rearing::SPEED => "mount-knows-speed",
            Rearing::JUMP => "mount-knows-jump",
            _ => return,
        };
        if hidden {
            self.notice(key);
        }
    }

    pub(super) fn save_strain(&self, mob: &Mob, data: &mut SavedData) {
        let livestock = self.rules.husbandry.livestock(mob.kind);
        let hides = livestock.and_then(|kind| kind.hides.as_ref());
        let hide = hides.zip(mob.rearing.hide);
        if let Some(hide) = hide.and_then(|(hides, hide)| hides.get(hide)) {
            data.0
                .insert(engine(HIDE), SavedValue::Id(hide.name.clone()));
        }
        if let Some(gifts) = mob.rearing.gifts {
            let part = |gift: f32| SavedValue::Int((gift * PRECISION).round() as i64);
            let parts = [gifts.speed, gifts.jump, gifts.health].map(part).to_vec();
            data.0.insert(engine(GIFTS), SavedValue::List(parts));
        }
        for (key, bit) in KNOWN {
            if mob.rearing.known & bit != 0 {
                data.0.insert(engine(key), SavedValue::Int(1));
            }
        }
    }

    /// `drawn` is what it is without a word in the save.
    pub(super) fn strain_from(&self, mob: &Mob, drawn: Rearing) -> Rearing {
        let livestock = self.rules.husbandry.livestock(mob.kind);
        let hides = livestock.and_then(|kind| kind.hides.as_ref());
        let hide = match mob.data.0.get(&engine(HIDE)) {
            Some(SavedValue::Id(name)) => hides.and_then(|hides| hides.named(name)),
            _ => None,
        };
        let gifts = match mob.data.0.get(&engine(GIFTS)) {
            Some(SavedValue::List(parts)) => gifts_of(parts),
            _ => None,
        };
        let known = (KNOWN.iter())
            .filter(|(key, _)| mob.data.0.contains_key(&engine(key)))
            .fold(0, |known, (_, bit)| known | bit);
        Rearing {
            hide: hide.or(drawn.hide),
            gifts: drawn.gifts.map(|drawn| gifts.unwrap_or(drawn)),
            known,
            ..Rearing::default()
        }
    }
}

fn gifts_of(parts: &[SavedValue]) -> Option<Gifts> {
    let part = |value: &SavedValue| match value {
        SavedValue::Int(part) => Some((*part as f32 / PRECISION).clamp(0.0, 1.0)),
        _ => None,
    };
    let [speed, jump, health] = parts else {
        return None;
    };
    Some(Gifts {
        speed: part(speed)?,
        jump: part(jump)?,
        health: part(health)?,
    })
}
