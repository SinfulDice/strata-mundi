//! Harm to any living body, whatever its source: the reduction (armour, resistances,
//! invulnerability) is `survival::take_hit`; a player's equipment and effects defend
//! them. At 0 health a player dies (`death`).

use super::Game;
use crate::ecs::{Entity, Rearing};
use std::sync::Arc;
use strata_core::id::Identifier;
use strata_core::survival::{Defences, take_hit};
use strata_core::worn::Equipment;
use strata_protocol::{EntityAction, HurtView, ServerMessage};

impl Game {
    /// Hurts `entity` with `amount` of `kind`; returns the health taken. Creative and
    /// spectator players are never hurt.
    pub fn hurt(&mut self, entity: Entity, kind: &Identifier, amount: f32) -> f32 {
        if self.is_invulnerable_entity(entity) {
            return 0.0;
        }
        let survival = Arc::clone(&self.rules.survival);
        let def = survival.damage.get(kind);
        let (share, _) = self.answer_to(entity, kind);
        let equipment = self.worn_by(entity);
        let harness = (self.ecs.mobs.get(entity)).map_or(0, |mob| mob.tack.bonus.protection());
        let effects = self.ecs.effects.get(entity).cloned();
        let defences = Defences {
            protection: (equipment.as_ref()).map_or(harness, |e| e.stats.protection),
            worn: equipment.as_ref().map(|e| &e.stats.values),
            effects: effects.as_ref(),
        };
        let Some(health) = self.ecs.healths.get_mut(entity) else {
            return 0.0;
        };
        let before = health.current;
        let rules = (&survival.rules, &survival.effects);
        let dealt = take_hit(health, def, amount * share, &defences, rules);
        // What goes on inside (hunger, bleeding) goes through a shield.
        let dealt = match self.ecs.effects.get_mut(entity) {
            Some(effects) if dealt > 0.0 && !def.is_some_and(|d| d.ignores_invulnerability) => {
                let left = effects.absorb(&survival.effects, dealt);
                health.current = before - left;
                left
            }
            _ => dealt,
        };
        if dealt > 0.0 {
            self.wake_with_pain(entity);
        }
        if dealt > 0.0 && entity == self.player {
            self.last_harm = Some(kind.clone());
            self.count_health("damage_taken", dealt);
            self.wake_up();
            self.ask_to_stand();
            if def.is_some_and(|d| d.armor) && defences.protection > 0 {
                self.wear_armor(amount);
            }
            self.messages.push(ServerMessage::Hurt(HurtView {
                kind: kind.clone(),
                amount: dealt,
                shakes: def.is_none_or(|d| d.shakes),
            }));
        }
        if dealt > 0.0 {
            self.mob_acted(entity, EntityAction::Hurt);
            self.learn_of(entity, Rearing::HEALTH);
            if def.is_some_and(|d| d.armor) {
                self.study_tack(entity);
            }
        }
        dealt
    }

    /// What `entity` wears (players only, until mobs have equipment).
    pub(super) fn worn_by(&self, entity: Entity) -> Option<Arc<Equipment>> {
        (entity == self.player).then(|| self.equipment())
    }

    /// A player in creative mode (mobs never are).
    pub(super) fn is_creative_entity(&self, entity: Entity) -> bool {
        (self.ecs.controls.get(entity)).is_some_and(|c| c.mode.is_creative())
    }

    /// A player nothing hurts and whose needs stay (creative, spectator).
    pub(super) fn is_invulnerable_entity(&self, entity: Entity) -> bool {
        (self.ecs.controls.get(entity)).is_some_and(|c| c.mode.invulnerable())
    }
}
