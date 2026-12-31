//! Creatures with an owner: how they take one, mending them, and staying where told; what
//! those that go along do is in `companions`. The save keeps the owner's name in `Mob::data`; alone in its world, the player is
//! the owner of all.

use super::{Game, Meal};
use crate::ecs::Entity;
use crate::game::tomb::LOCAL_PLAYER;
use crate::save::SavedValue;
use strata_core::companion::Order;
use strata_core::content::ItemId;
use strata_core::survival::engine;
use strata_protocol::EntityAction;

impl Game {
    pub(in crate::game) fn is_tame(&self, entity: Entity) -> bool {
        (self.ecs.mobs.get(entity)).is_some_and(|mob| mob.rearing.tame)
    }

    pub(in crate::game) fn owner_of(&self, entity: Entity) -> Option<Entity> {
        let owner = self.ecs.mobs.get(entity)?.owner()?;
        (self.is_tame(entity) && owner == LOCAL_PLAYER).then_some(self.player)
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

    /// Won over by its owner.
    pub(crate) fn give_owner(&mut self, entity: Entity) {
        self.own(entity);
        self.welcome(entity);
    }

    /// It has an owner from now on, who did nothing for it: born of two that had one.
    pub(in crate::game) fn own(&mut self, entity: Entity) {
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
        if !sits || !self.is_tame(entity) {
            return false;
        }
        let order = match self.order_of(entity) {
            Order::Stay => Order::Follow,
            _ => Order::Stay,
        };
        self.tell(entity, order);
        true
    }
}
