//! Growing up, and what is remembered of how a creature is raised (`Rearing`). Its species
//! says what it may do (`strata_core::livestock`).

use super::{Game, Meal};
use crate::ecs::{Entity, Mob, Rearing};
use crate::save::{SavedData, SavedValue};
use strata_core::companion::Order;
use strata_core::id::Identifier;
use strata_core::inventory::ItemStack;
use strata_core::livestock::Livestock;
use strata_core::survival::engine;
use strata_protocol::EntityAction;

/// Ticks between two looks at one.
const EVERY: u64 = 20;

impl Game {
    pub(in crate::game) fn livestock_of(&self, entity: Entity) -> Option<&Livestock> {
        let kind = self.ecs.mobs.get(entity)?.kind;
        self.rules.husbandry.livestock(kind)
    }

    pub(in crate::game) fn rearing(&self, entity: Entity) -> Option<Rearing> {
        self.ecs.mobs.get(entity).map(|mob| mob.rearing)
    }

    pub(in crate::game) fn rearing_mut(&mut self, entity: Entity) -> Option<&mut Rearing> {
        self.ecs.mobs.get_mut(entity).map(|mob| &mut mob.rearing)
    }

    pub(super) fn rearing_tick(&mut self) {
        let due: Vec<Entity> = (self.ecs.mobs.iter())
            .filter(|(entity, mob)| {
                let turn = self.tick.wrapping_add(entity.index() as u64);
                mob.awake
                    && turn.is_multiple_of(EVERY)
                    && self.rules.husbandry.livestock(mob.kind).is_some()
            })
            .map(|(entity, _)| entity)
            .collect();
        for entity in due {
            self.grow(entity);
            self.court(entity);
            self.lay(entity);
            let meal = self.would_eat(entity);
            let hungry = meal == Meal::Eaten && self.eats_alone(entity);
            let takes_meals = meal != Meal::Refused || self.is_hurt(entity);
            if let Some(rearing) = self.rearing_mut(entity) {
                (rearing.hungry, rearing.takes_meals) = (hungry, takes_meals);
            }
        }
    }

    /// Makes it a young one, just born, unless its species has none.
    pub(in crate::game) fn make_young(&mut self, entity: Entity) -> bool {
        let young = self.livestock_of(entity).and_then(|kind| kind.young);
        let (Some(young), Some(mob)) = (young, self.ecs.mobs.get_mut(entity)) else {
            return false;
        };
        mob.rearing.grown_at = Some(mob.age.saturating_add(young.grows));
        self.set_scale(entity, young.scale.0);
        true
    }

    /// One grown up leaves what its species lays, then waits again.
    fn lay(&mut self, entity: Entity) {
        let lays = self.livestock_of(entity).and_then(|kind| kind.lays);
        let (Some(lays), Some(at)) = (lays, self.middle_of(entity)) else {
            return;
        };
        let mut chance = self.chance(entity, 16);
        let Some(mob) = (self.ecs.mobs.get_mut(entity)).filter(|mob| !mob.rearing.is_young())
        else {
            return;
        };
        let (soonest, latest) = lays.every;
        let wait = (chance.next_u64() % u64::from(latest - soonest + 1)) as u32;
        let next = mob.age.saturating_add(soonest + wait);
        let due = mob.rearing.lays_at.is_some_and(|due| mob.age >= due);
        if !due && mob.rearing.lays_at.is_some() {
            return;
        }
        mob.rearing.lays_at = Some(next);
        if due {
            let stack = ItemStack::new(lays.item, chance.count(lays.count), &self.rules);
            self.spill([stack], at);
            self.mob_acted(entity, EntityAction::Lay);
        }
    }

    /// Takes the size of its age.
    pub(super) fn grow(&mut self, entity: Entity) {
        let young = self.livestock_of(entity).and_then(|kind| kind.young);
        let Some(mob) = self.ecs.mobs.get_mut(entity) else {
            return;
        };
        let Some(grown_at) = mob.rearing.grown_at else {
            return;
        };
        let left = grown_at.saturating_sub(mob.age);
        let scale = match young.filter(|_| left > 0) {
            Some(young) => young.scale_with(left),
            None => {
                mob.rearing.grown_at = None;
                1.0
            }
        };
        if mob.growing.unwrap_or(mob.scale) != scale {
            self.resize_mob(entity, scale);
        }
    }

    /// `Mob::data` with what raising it changed; what this version does not know stays.
    pub(super) fn rearing_data(&self, mob: &Mob) -> SavedData {
        let mut data = mob.data.clone();
        let later = |age: u32| (age > mob.age).then_some(age);
        keep_int(&mut data, "sated_until", later(mob.sated_until));
        self.save_tether(mob, &mut data);
        self.save_tack(&mob.tack, &mut data);
        self.save_strain(mob, &mut data);
        let Some(kind) = self.rules.husbandry.livestock(mob.kind) else {
            return data;
        };
        let rearing = &mob.rearing;
        let ages = [
            ("grown_at", rearing.grown_at),
            ("rests_until", later(rearing.rests_until)),
            ("loves_until", later(rearing.loves_until)),
            ("milked_until", later(rearing.milked_until)),
            ("shorn", rearing.shorn.then_some(1)),
            ("lays_at", rearing.lays_at),
            ("trust_left", rearing.trust_left.map(u32::from)),
        ];
        for (key, value) in ages {
            keep_int(&mut data, key, value);
        }
        // Worlds of the first v0.4 only knew « sits ».
        keep_int(&mut data, "sits", None);
        match rearing.order {
            Order::Follow => data.0.remove(&engine("order")),
            order => (data.0).insert(engine("order"), SavedValue::Text(order.name().to_owned())),
        };
        let color = (kind.coat.as_ref())
            .zip(rearing.coat)
            .and_then(|(coat, color)| coat.get(color));
        if let Some(color) = color {
            (data.0).insert(engine("coat"), SavedValue::Id(color.dye.clone()));
        }
        data
    }

    /// The reverse; `drawn` are the looks it has without a word in the save.
    pub(super) fn rearing_from(&self, mob: &Mob, drawn: Rearing) -> Rearing {
        let Some(kind) = self.rules.husbandry.livestock(mob.kind) else {
            return Rearing::default();
        };
        let int = |key: &'static str| match mob.data.0.get(&engine(key)) {
            Some(SavedValue::Int(value)) => u32::try_from(*value).ok(),
            _ => None,
        };
        let dye: Option<&Identifier> = match mob.data.0.get(&engine("coat")) {
            Some(SavedValue::Id(dye)) => Some(dye),
            _ => None,
        };
        let coat = kind.coat.as_ref();
        Rearing {
            grown_at: int("grown_at"),
            rests_until: int("rests_until").unwrap_or(0),
            loves_until: int("loves_until").unwrap_or(0),
            milked_until: int("milked_until").unwrap_or(0),
            shorn: int("shorn").is_some() && coat.is_some(),
            lays_at: int("lays_at"),
            trust_left: int("trust_left").and_then(|left| u16::try_from(left).ok()),
            tame: mob.owner().is_some(),
            order: match mob.data.0.get(&engine("order")) {
                _ if mob.owner().is_none() => Order::Follow,
                Some(SavedValue::Text(name)) => Order::from_name(name).unwrap_or_default(),
                _ if int("sits").is_some() => Order::Stay,
                _ => Order::Follow,
            },
            // One whose colour is gone with its pack is seen without a coat, and gets it
            // back with the pack.
            coat: match dye {
                Some(dye) => coat.and_then(|coat| coat.color_of(dye)),
                None => drawn.coat,
            },
            ..self.strain_from(mob, drawn)
        }
    }
}

fn keep_int(data: &mut SavedData, key: &'static str, value: Option<u32>) {
    match value {
        Some(value) => data.0.insert(engine(key), SavedValue::Int(value.into())),
        None => data.0.remove(&engine(key)),
    };
}
