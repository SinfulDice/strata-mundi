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
/// How far from the player what the sun does is seen, in blocks.
const NOTICED: f64 = 32.0;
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
            let lit_until = self.ecs.mobs.get(entity).map_or(0, |mob| mob.lit_until);
            self.give_effect(entity, &fire);
            let sunburn = Sunburn {
                tick: self.tick,
                on_built: self.last_stood_on_built(entity, loader),
                fatal: false,
            };
            if let Some(mob) = self.ecs.mobs.get_mut(entity) {
                (mob.sun, mob.lit_until) = (Some(sunburn), lit_until);
            }
        }
        if self.is_burning(entity) {
            self.mob_acted(entity, EntityAction::Burn);
        }
    }

    /// Damage of this type was just done to it.
    pub(in crate::game) fn note_burnt(&mut self, entity: Entity, kind: &Identifier) {
        let tick = self.tick;
        let dead = (self.ecs.healths.get(entity)).is_some_and(Health::is_dead);
        if dead
            && *kind == engine("burning")
            && let Some(mob) = self.ecs.mobs.get_mut(entity)
            && tick >= mob.lit_until
            && let Some(sun) = &mut mob.sun
        {
            sun.fatal = true;
        }
    }

    /// Something else than the sun set it on fire: lava, flames, a torch.
    pub(in crate::game) fn note_lit(&mut self, entity: Entity, grant: &EffectGrant) {
        let until = self.tick + (f64::from(grant.seconds) * 20.0).round() as u64;
        if grant.effect == engine("burning")
            && let Some(mob) = self.ecs.mobs.get_mut(entity)
        {
            mob.lit_until = mob.lit_until.max(until);
        }
    }

    /// The sun alone killed it, in the wild: neither the player, their companions nor what
    /// they built has anything to do with it.
    pub(super) fn is_scorched(&self, mob: &Mob) -> bool {
        let since = |tick: u64| self.tick.saturating_sub(tick);
        let fresh = |sun: Sunburn| since(sun.tick) <= EVERY + (LINGERS * 20.0) as u64;
        let blows = [mob.struck, mob.bitten].into_iter().flatten();
        let struck = blows.into_iter().any(|tick| since(tick) <= CREDIT);
        !struck && (mob.sun).is_some_and(|sun| sun.fatal && !sun.on_built && fresh(sun))
    }

    /// In the air, what it was on when last looked at, or what is right below.
    fn last_stood_on_built(&self, entity: Entity, loader: &ColumnLoader) -> bool {
        let Some(body) = self.ecs.bodies.get(entity) else {
            return false;
        };
        let before = self.ecs.mobs.get(entity).and_then(|mob| mob.sun);
        if let Some(sun) = before.filter(|_| !body.on_ground) {
            return sun.on_built;
        }
        let feet = body.position.floor();
        // A slab is at the height of the feet.
        (0..2).any(|down| {
            let at = BlockPos::new(feet.x as i32, feet.y as i32 - down, feet.z as i32);
            loader.block(at).is_some_and(|block| self.is_built(block))
        })
    }

    /// The first time the player sees the sun leave nothing of a monster, their journal says
    /// why (`strata:sunburnt`, if the packs have it).
    pub(super) fn note_sunburnt(&mut self, entity: Entity) {
        let note = engine("sunburnt");
        let place = |entity| self.ecs.bodies.get(entity).map(|body| body.position);
        let near = (place(entity).zip(place(self.player)))
            .is_some_and(|(at, player)| at.distance(player) <= NOTICED);
        let scorched = (self.ecs.mobs.get(entity)).is_some_and(|mob| self.is_scorched(mob));
        let known = self.journal.contains(&note) || self.is_creative();
        if near && scorched && !known && self.rules.messages.messages.contains_key(&note) {
            self.write_journal(&[note]);
            self.notice("sunburnt-noted");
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
