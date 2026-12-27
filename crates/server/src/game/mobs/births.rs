//! Feeding, looking for a mate and young ones. A farm feeds and breeds as a hand does: food
//! on the ground is enough. What stops it is the room there is (`has_room_for_young`).

use super::{Game, MAX_MOBS};
use crate::ecs::Entity;
use strata_core::content::{EntityTypeId, ItemId};
use strata_core::rng::Rng;
use strata_protocol::EntityAction;

/// Between the bodies of two mates, in blocks.
const TOGETHER: f64 = 1.0;
/// Creatures of a category raised at most: so many times its share of the setting, and
/// never fewer than a small farm.
const FARMED: u32 = 2;
const SMALL_FARM: u32 = 16;
/// A young one leaves what lies on the ground alone this long after a meal, in ticks: the
/// others get some too.
const DIGESTS: u32 = 1200;

/// What came of a meal.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(in crate::game) enum Meal {
    Eaten,
    /// It has no use for it now.
    Refused,
    /// It would breed, but there are too many around already.
    Crowded,
}

impl Game {
    /// Whether a meal would be of any use to it, and there is room for a young.
    pub(super) fn wants_food(&self, entity: Entity) -> bool {
        let digests =
            (self.ecs.mobs.get(entity)).is_none_or(|mob| mob.rearing.rests_until > mob.age);
        !digests && self.would_eat(entity) == Meal::Eaten
    }

    fn would_eat(&self, entity: Entity) -> Meal {
        let Some((kind, mob)) = self.livestock_of(entity).zip(self.ecs.mobs.get(entity)) else {
            return Meal::Refused;
        };
        let rearing = &mob.rearing;
        if rearing.is_young() {
            let grows = kind.young.is_some_and(|young| young.meal > 0.0);
            return if grows { Meal::Eaten } else { Meal::Refused };
        }
        if kind.breeding.is_none() || rearing.rests_until.max(rearing.loves_until) > mob.age {
            return Meal::Refused;
        }
        match self.has_room_for_young(entity) {
            true => Meal::Eaten,
            false => Meal::Crowded,
        }
    }

    /// It eats one `item` of what is given to it.
    pub(in crate::game) fn feed(&mut self, entity: Entity, item: ItemId, by_hand: bool) -> Meal {
        let Some(kind) = (self.livestock_of(entity)).filter(|kind| kind.eats.contains(&item))
        else {
            return Meal::Refused;
        };
        let (young, breeding) = (kind.young, kind.breeding);
        let meal = self.would_eat(entity);
        let Some(mob) = (self.ecs.mobs.get_mut(entity)).filter(|_| meal == Meal::Eaten) else {
            return meal;
        };
        let (age, rearing) = (mob.age, &mut mob.rearing);
        match (rearing.grown_at, young, breeding) {
            (Some(grown_at), Some(young), _) => {
                let left = grown_at.saturating_sub(age) as f32 * (1.0 - young.meal);
                rearing.grown_at = Some(age.saturating_add(left as u32));
                if !by_hand {
                    rearing.rests_until = age.saturating_add(DIGESTS);
                }
                rearing.hungry = false;
            }
            (_, _, Some(breeding)) => {
                rearing.loves_until = age.saturating_add(breeding.ready);
                rearing.by_hand = by_hand;
                rearing.hungry = false;
            }
            _ => {}
        }
        self.keep(entity);
        self.mob_acted(entity, EntityAction::Eat);
        self.grow(entity);
        Meal::Eaten
    }

    /// Someone takes care of it: it does not vanish and leaves its place to a wild one.
    pub(super) fn keep(&mut self, entity: Entity) {
        if let Some(mob) = self.ecs.mobs.get_mut(entity) {
            mob.keep();
        }
    }

    fn is_in_love(&self, entity: Entity) -> bool {
        (self.ecs.mobs.get(entity)).is_some_and(|mob| {
            mob.awake && !mob.rearing.is_young() && mob.rearing.loves_until > mob.age
        })
    }

    /// Finds its mate, and breeds with it once they are together.
    pub(super) fn court(&mut self, entity: Entity) {
        let mate = self.is_in_love(entity).then(|| self.find_mate(entity));
        if let Some(rearing) = self.rearing_mut(entity) {
            rearing.mate = mate.flatten().map(|(mate, _)| mate);
        }
        let Some(mate) = mate else {
            return;
        };
        self.mob_acted(entity, EntityAction::Love);
        if let Some((mate, true)) = mate {
            self.breed(entity, mate);
        }
    }

    /// The nearest of its species that looks for one too, and whether it is beside it.
    fn find_mate(&self, entity: Entity) -> Option<(Entity, bool)> {
        let within = self.livestock_of(entity)?.breeding?.within;
        let kind = self.ecs.mobs.get(entity)?.kind;
        let body = self.ecs.bodies.get(entity)?;
        let (away, mate, width) = (self.ecs.mobs.iter())
            .filter(|&(other, mob)| other != entity && mob.kind == kind && self.is_in_love(other))
            .filter_map(|(other, _)| {
                let theirs = self.ecs.bodies.get(other)?;
                let away = theirs.position.distance(body.position);
                Some((away, other, theirs.stature.width))
            })
            .filter(|(away, ..)| *away <= within)
            .min_by(|a, b| a.0.total_cmp(&b.0).then(a.1.cmp(&b.1)))?;
        let beside = (width + body.stature.width) / 2.0 + TOGETHER;
        Some((mate, away <= beside))
    }

    fn breed(&mut self, one: Entity, other: Entity) {
        let Some(breeding) = self.livestock_of(one).and_then(|kind| kind.breeding) else {
            return;
        };
        let by_hand = [one, other]
            .into_iter()
            .any(|parent| self.rearing(parent).is_some_and(|r| r.by_hand));
        let born = match self.has_room_for_young(one) {
            true => self.give_birth(one, other),
            false => None,
        };
        // Whatever came of it: what they ate is spent.
        for parent in [one, other] {
            if let Some(mob) = self.ecs.mobs.get_mut(parent) {
                let rests = mob.age.saturating_add(breeding.rests);
                mob.rearing.loves_until = 0;
                mob.rearing.mate = None;
                mob.rearing.rests_until = if born.is_some() { rests } else { 0 };
            }
        }
        if let Some((born, body)) = born.and_then(|born| Some((born, *self.ecs.bodies.get(born)?)))
            && by_hand
        {
            let (least, most) = breeding.xp;
            let roll = self.chance(born, 12).next_u64();
            let points = least + (roll % (u64::from(most - least) + 1)) as u32;
            self.spawn_xp(points, body.position);
            self.count("animals_bred", 1);
        }
    }

    /// The young stands where the first parent is, which has room enough.
    fn give_birth(&mut self, one: Entity, other: Entity) -> Option<Entity> {
        let (kind, yaw) = (self.ecs.mobs.get(one)).map(|mob| (mob.kind, mob.yaw))?;
        let at = self.ecs.bodies.get(one)?.position;
        let parents = self.rearing(one)?.coat.zip(self.rearing(other)?.coat);
        let born = self.spawn_mob(kind, at, yaw)?;
        if !self.make_young(born) {
            self.remove_mob(born);
            return None;
        }
        let mut rng: Rng = self.chance(born, 11);
        let coat = (self.livestock_of(born).and_then(|kind| kind.coat.as_ref()))
            .zip(parents)
            .map(|(coat, parents)| coat.inherited(parents, &mut rng));
        if let Some(rearing) = self.rearing_mut(born) {
            rearing.coat = coat;
        }
        self.keep(born);
        self.mob_acted(one, EntityAction::Born);
        Some(born)
    }

    fn has_room_for_young(&self, entity: Entity) -> bool {
        let breeding = self.livestock_of(entity).and_then(|kind| kind.breeding);
        let (Some(breeding), Some(mob), Some(body)) = (
            breeding,
            self.ecs.mobs.get(entity),
            self.ecs.bodies.get(entity),
        ) else {
            return false;
        };
        let near = |other: Entity| {
            (self.ecs.bodies.get(other))
                .is_some_and(|other| other.position.distance(body.position) <= breeding.around)
        };
        let (mut kin, mut farmed) = (0, 0);
        let category = self.rules.spawning.category_of(mob.kind);
        for (other, theirs) in self.ecs.mobs.iter() {
            kin += u32::from(theirs.kind == mob.kind && near(other));
            farmed += u32::from(self.rules.spawning.category_of(theirs.kind) == category);
        }
        kin < breeding.most && farmed < self.most_farmed(mob.kind) && self.ecs.mobs.len() < MAX_MOBS
    }

    fn most_farmed(&self, kind: EntityTypeId) -> u32 {
        let spawning = &self.rules.spawning;
        let share = (spawning.category_of(kind)).map_or(0, |category| {
            spawning.limit(category, self.creature_limit())
        });
        (share * FARMED).max(SMALL_FARM)
    }
}
