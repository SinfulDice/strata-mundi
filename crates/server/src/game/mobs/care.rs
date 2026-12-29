//! What the hand of the player does to a creature: dyeing, shearing, milking, feeding,
//! leading.
//! Nothing is used up by what is refused.

use super::{Game, births::Meal};
use crate::ecs::Entity;
use crate::loader::ColumnLoader;
use glam::DVec3;
use strata_core::content::ItemId;
use strata_core::inventory::ItemStack;
use strata_protocol::commands::Feedback;
use strata_protocol::{EntityAction, ServerMessage};

impl Game {
    /// Right click on a creature within reach.
    pub(in crate::game) fn tend_mob(&mut self, loader: &ColumnLoader, entity: Entity) -> bool {
        let alive = self.is_there(entity);
        let near = self
            .aimed_boxes(entity)
            .iter()
            .any(|space| self.reaches(space));
        let held = self.held_item();
        if !(alive && near) || held.is_none() && !self.heeds_hand(entity) || !self.take_action() {
            return false;
        }
        let Some(item) = held else {
            return self.handle(loader, entity);
        };
        let served = self.dye_coat(entity, item)
            || self.shear(entity)
            || self.milk(entity, item)
            || self.leash_mob(entity, item)
            || self.harness_up(entity, item);
        if served {
            return true;
        }
        match self.hand_feed(entity, item) {
            Meal::Eaten => true,
            Meal::Crowded => false,
            // The leash that has just been put on is not taken off by one click too many.
            Meal::Refused if self.is_leash(item) && self.tether(entity).is_some() => false,
            Meal::Refused => self.handle(loader, entity),
        }
    }

    /// Whether an empty hand means something to it.
    fn heeds_hand(&self, entity: Entity) -> bool {
        let mount = (self.ecs.mobs.get(entity))
            .and_then(|mob| self.rules.entity(mob.kind))
            .is_some_and(|species| species.mount.is_some());
        mount || self.is_tame(entity) || self.tether(entity).is_some()
    }

    /// What a click does when the item in hand is of no use to it.
    fn handle(&mut self, loader: &ColumnLoader, entity: Entity) -> bool {
        let sneaks = (self.ecs.controls.get(self.player)).is_some_and(|control| control.sneaking);
        if sneaks && self.open_mount(loader, entity) {
            return true;
        }
        self.unleash(entity) || self.climb_on(loader, entity) || self.tell_to_sit(entity)
    }

    fn dye_coat(&mut self, entity: Entity, item: ItemId) -> bool {
        let color = (self
            .livestock_of(entity)
            .and_then(|kind| kind.coat.as_ref()))
        .and_then(|coat| coat.dyed_by(item));
        let Some(rearing) = self
            .rearing(entity)
            .filter(|rearing| color.is_some() && !rearing.shorn && rearing.coat != color)
        else {
            return false;
        };
        if let Some(mine) = self.rearing_mut(entity) {
            *mine = crate::ecs::Rearing {
                coat: color,
                ..rearing
            };
        }
        self.consume_held();
        self.tended(entity, EntityAction::Dye);
        true
    }

    fn shear(&mut self, entity: Entity) -> bool {
        let tool = self.held_tool();
        let sheared = self.livestock_of(entity).and_then(|kind| {
            let coat = kind.coat.as_ref()?;
            let rearing = self.rearing(entity)?;
            let color = coat.get(rearing.coat?)?;
            let ripe = !rearing.shorn && !rearing.is_young();
            (ripe && tool.is_some_and(|tool| tool.is(&coat.tool)))
                .then_some((color.gives, coat.count))
        });
        let (Some((wool, count)), Some(middle)) = (sheared, self.middle_of(entity)) else {
            return false;
        };
        if let Some(rearing) = self.rearing_mut(entity) {
            rearing.shorn = true;
        }
        let count = self.chance(entity, 13).count(count);
        self.spill([ItemStack::new(wool, count, &self.rules)], middle);
        self.wear_held(1);
        self.tended(entity, EntityAction::Shear);
        true
    }

    fn milk(&mut self, entity: Entity, item: ItemId) -> bool {
        let milk = (self.livestock_of(entity).and_then(|kind| kind.milk))
            .filter(|milk| milk.takes == item);
        let ready = self
            .ecs
            .mobs
            .get_mut(entity)
            .filter(|mob| !mob.rearing.is_young() && mob.rearing.milked_until <= mob.age);
        let (Some(milk), Some(mob)) = (milk, ready) else {
            return false;
        };
        mob.rearing.milked_until = mob.age.saturating_add(milk.every);
        self.exchange_held(milk.gives);
        self.tended(entity, EntityAction::Milk);
        true
    }

    fn hand_feed(&mut self, entity: Entity, item: ItemId) -> Meal {
        let meal = self.feed(entity, item, true);
        match meal {
            Meal::Eaten => self.consume_held(),
            Meal::Crowded => {
                let crowded = Feedback::error("creature-crowded", &[]);
                self.messages.push(ServerMessage::Notice(crowded));
            }
            Meal::Refused => {}
        }
        meal
    }

    fn tended(&mut self, entity: Entity, action: EntityAction) {
        self.keep(entity);
        self.mob_acted(entity, action);
    }

    pub(super) fn middle_of(&self, entity: Entity) -> Option<DVec3> {
        let body = self.ecs.bodies.get(entity)?;
        Some(body.position + DVec3::Y * (body.stature.height / 2.0))
    }
}
