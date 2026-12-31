//! The sun on the creatures it burns (`burns` in `mob`): under the open sky, by day, dry
//! and with nothing on the head, they catch fire. Whether they mind is up to their mind.

use super::Game;
use crate::ecs::Entity;
use crate::loader::ColumnLoader;
use crate::save::{SavedData, SavedValue};
use strata_core::content::{ItemId, MobDef};
use strata_core::survival::{EffectGrant, engine};
use strata_protocol::EntityAction;

/// Ticks between two looks at the sky; each creature has its own turn.
const EVERY: u64 = 20;
/// Seconds it goes on burning once in the shade.
const LINGERS: f32 = 4.0;
/// What in `Mob::data` says what it has on its head.
const HELMET: &str = "helmet";

impl Game {
    pub(super) fn sun_tick(
        &mut self,
        entity: Entity,
        def: &MobDef,
        wet: bool,
        loader: &ColumnLoader,
    ) {
        let turn = self.tick.wrapping_add(entity.to_bits());
        if !turn.is_multiple_of(EVERY) {
            return;
        }
        if def.burns && !wet && self.is_day() && self.is_in_the_sun(entity, loader) {
            let fire = EffectGrant {
                effect: engine("burning"),
                seconds: LINGERS,
                strength: 1.0,
            };
            if let Some(effects) = self.ecs.effects.get_mut(entity) {
                effects.give(&fire);
            }
        }
        if self.is_burning(entity) {
            self.mob_acted(entity, EntityAction::Burn);
        }
    }

    fn is_in_the_sun(&self, entity: Entity, loader: &ColumnLoader) -> bool {
        let bare = (self.ecs.mobs.get(entity)).is_some_and(|mob| mob.helmet.is_none());
        let head = self.ecs.bodies.get(entity).map(|body| body.eyes());
        bare && head.is_some_and(|head| !self.is_covered(head, loader))
    }

    pub(in crate::game) fn put_helmet_on(&mut self, entity: Entity, helmet: ItemId) {
        let name = self.rules.items().identifier(helmet).cloned();
        if let (Some(mob), Some(name)) = (self.ecs.mobs.get_mut(entity), name) {
            mob.data.0.insert(engine(HELMET), SavedValue::Id(name));
            mob.helmet = Some(helmet);
        }
    }

    pub(super) fn helmet_from(&self, data: &SavedData) -> Option<ItemId> {
        match data.0.get(&engine(HELMET)) {
            Some(SavedValue::Id(name)) => self.rules.items().key(name),
            _ => None,
        }
    }
}
