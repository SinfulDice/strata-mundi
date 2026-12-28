//! Creatures with an owner: how they take one, who they fight for them, and staying where
//! told. The save keeps the owner's name in `Mob::data`; alone in its world, the player is
//! the owner of all.

use super::{Game, Meal};
use crate::ecs::Entity;
use crate::game::minds::ticks;
use crate::game::tomb::LOCAL_PLAYER;
use crate::save::SavedValue;
use glam::DVec3;
use strata_core::content::ItemId;
use strata_core::survival::engine;
use strata_protocol::EntityAction;

/// Seconds the pets remember who fights their owner, and how far they are called from.
const FEUD: f32 = 10.0;
const CALL: f64 = 32.0;

#[derive(Debug, Default)]
pub struct Pets {
    /// Who struck the owner, or whom the owner struck, and when.
    foe: Option<(Entity, u64)>,
}

impl Game {
    pub(in crate::game) fn is_tame(&self, entity: Entity) -> bool {
        (self.ecs.mobs.get(entity)).is_some_and(|mob| mob.rearing.tame)
    }

    pub(in crate::game) fn owner_of(&self, entity: Entity) -> Option<Entity> {
        self.is_tame(entity).then_some(self.player)
    }

    /// Whether a meal wins it over: a wild one of a species that may be tamed.
    pub(in crate::game) fn may_be_tamed(&self, entity: Entity) -> bool {
        !self.is_tame(entity)
            && (self.livestock_of(entity)).is_some_and(|kind| kind.taming.is_some())
    }

    /// One more meal from the hand; the last one gives it an owner.
    pub(super) fn win_over(&mut self, entity: Entity, item: ItemId, by_hand: bool) -> Meal {
        let taming = self.livestock_of(entity).and_then(|kind| {
            let taming = kind.taming.as_ref()?;
            taming.eats.contains(&item).then_some(taming.meals)
        });
        let Some(meals) = taming.filter(|_| by_hand && self.would_eat(entity) == Meal::Eaten)
        else {
            return Meal::Refused;
        };
        let drawn = self.chance(entity, 17).count(meals);
        self.sate(entity);
        self.keep(entity);
        self.mob_acted(entity, EntityAction::Eat);
        let left = self.rearing_mut(entity).map_or(0, |rearing| {
            let left = rearing.trust_left.unwrap_or(drawn).saturating_sub(1);
            rearing.trust_left = (left > 0).then_some(left);
            left
        });
        if left == 0 {
            self.give_owner(entity);
        }
        Meal::Eaten
    }

    /// Whether a meal from its owner would make it better.
    pub(super) fn is_hurt(&self, entity: Entity) -> bool {
        let heals = (self.livestock_of(entity))
            .is_some_and(|kind| (kind.taming.as_ref()).is_some_and(|taming| taming.heals > 0.0));
        let health = self.ecs.healths.get(entity);
        heals && self.is_tame(entity) && health.is_some_and(|health| health.current < health.max)
    }

    pub(super) fn mend(&mut self, entity: Entity, item: ItemId) -> bool {
        let heals = (self.livestock_of(entity)).and_then(|kind| {
            let taming = kind.taming.as_ref()?;
            (kind.eats.contains(&item) || taming.eats.contains(&item)).then_some(taming.heals)
        });
        let Some(heals) = heals.filter(|_| self.is_hurt(entity)) else {
            return false;
        };
        if let Some(health) = self.ecs.healths.get_mut(entity) {
            health.heal(heals);
        }
        self.mob_acted(entity, EntityAction::Eat);
        true
    }

    pub(super) fn give_owner(&mut self, entity: Entity) {
        let Some(mob) = self.ecs.mobs.get_mut(entity) else {
            return;
        };
        let name = SavedValue::Text(LOCAL_PLAYER.to_owned());
        mob.data.0.insert(engine("owner"), name);
        mob.rearing.tame = true;
        mob.rearing.takes_meals = false;
        if let Some(thoughts) = self.ecs.thoughts.get_mut(entity) {
            thoughts.offence = None;
        }
        self.mob_acted(entity, EntityAction::Tame);
    }

    /// Its owner tells it to stay, or to come again.
    pub(super) fn tell_to_sit(&mut self, entity: Entity) -> bool {
        let kind = self.livestock_of(entity);
        let sits = kind.is_some_and(|kind| kind.taming.as_ref().is_some_and(|t| t.sits));
        let obeys = sits && self.is_tame(entity);
        if let Some(rearing) = self.rearing_mut(entity).filter(|_| obeys) {
            rearing.sits = !rearing.sits;
        }
        obeys
    }

    /// A blow given or taken by an owner calls their pets. Those someone raises are no foes
    /// when struck; one that strikes the owner is, unless it has an owner too.
    pub(in crate::game) fn note_foe(&mut self, victim: Entity, by: Entity) {
        let foe = match self.player {
            player if player == victim => by,
            player if player == by => victim,
            _ => return,
        };
        let fair = (self.ecs.mobs.get(foe)).is_some_and(|mob| match foe == by {
            true => !mob.rearing.tame,
            false => !mob.is_kept(),
        });
        let (Some(known), Some(at)) = (self.known_now(foe).filter(|_| fair), self.owner_place())
        else {
            return;
        };
        self.pets.foe = Some((foe, self.tick));
        let called: Vec<Entity> = (self.ecs.mobs.iter())
            .filter(|(_, mob)| mob.rearing.tame && !mob.rearing.sits)
            .map(|(entity, _)| entity)
            .filter(|&pet| {
                let body = self.ecs.bodies.get(pet);
                body.is_some_and(|body| body.position.distance(at) <= CALL)
            })
            .collect();
        for pet in called {
            if let Some(thoughts) = self.ecs.thoughts.get_mut(pet) {
                thoughts.asleep = None;
                thoughts.known.retain(|known| known.entity != foe);
                thoughts.known.push(known);
            }
        }
    }

    fn owner_place(&self) -> Option<DVec3> {
        self.player_body().map(|body| body.position)
    }

    pub(in crate::game) fn is_foe(&self, entity: Entity) -> bool {
        (self.pets.foe).is_some_and(|(foe, tick)| {
            foe == entity && self.tick.saturating_sub(tick) <= ticks(FEUD)
        })
    }
}
