//! The sun on the creatures it burns (`burns` in `mob`): under the open sky, by day, dry
//! and with nothing on the head, they catch fire. Whether they mind is up to their mind.

use super::Game;
use super::life::CREDIT;
use crate::ecs::{Entity, Mob, Sunburn};
use crate::loader::ColumnLoader;
use crate::save::{SavedData, SavedValue};
use strata_core::content::{ItemId, MobDef};
use strata_core::coords::BlockPos;
use strata_core::id::Identifier;
use strata_core::survival::{EffectGrant, Health, engine};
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
            let sunburn = Sunburn {
                tick: self.tick,
                on_built: self.stands_on_built(entity, loader),
                fatal: false,
            };
            if let Some(mob) = self.ecs.mobs.get_mut(entity) {
                mob.sun = Some(sunburn);
            }
        }
        if self.is_burning(entity) {
            self.mob_acted(entity, EntityAction::Burn);
        }
    }

    /// Damage of this type was just done to it.
    pub(in crate::game) fn note_burnt(&mut self, entity: Entity, kind: &Identifier) {
        let dead = (self.ecs.healths.get(entity)).is_some_and(Health::is_dead);
        if dead
            && *kind == engine("burning")
            && let Some(mob) = self.ecs.mobs.get_mut(entity)
            && let Some(sun) = &mut mob.sun
        {
            sun.fatal = true;
        }
    }

    /// The sun alone killed it, in the wild: neither the player nor what they built has
    /// anything to do with it.
    pub(super) fn is_scorched(&self, mob: &Mob) -> bool {
        let since = |tick: u64| self.tick.saturating_sub(tick);
        let fresh = |sun: Sunburn| since(sun.tick) <= EVERY + (LINGERS * 20.0) as u64;
        let struck = mob.struck.is_some_and(|tick| since(tick) <= CREDIT);
        !struck && (mob.sun).is_some_and(|sun| sun.fatal && !sun.on_built && fresh(sun))
    }

    fn stands_on_built(&self, entity: Entity, loader: &ColumnLoader) -> bool {
        let Some(feet) = self
            .ecs
            .bodies
            .get(entity)
            .map(|body| body.position.floor())
        else {
            return false;
        };
        // A slab is at the height of the feet.
        (0..2).any(|down| {
            let at = BlockPos::new(feet.x as i32, feet.y as i32 - down, feet.z as i32);
            loader.block(at).is_some_and(|block| self.is_built(block))
        })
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
