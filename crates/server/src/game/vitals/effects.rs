//! Status effects and curses on any body: every one is given here, whatever its source,
//! then told, kept in step and lifted.

use crate::ecs::{Aim, Entity};
use crate::game::Game;
use crate::loader::ColumnLoader;
use glam::DVec3;
use std::sync::Arc;
use strata_core::id::Identifier;
use strata_core::mind::Channel;
use strata_core::survival::{Act, Comfort, EffectGrant, EffectPulse, Inflict};
use strata_protocol::ServerMessage;
use strata_protocol::commands::Feedback;

/// The slowest anybody goes, whatever adds up.
const LEAST_PACE: f32 = 0.1;
/// How far from what scares it a creature runs, in blocks.
const SCARED_AWAY: f64 = 14.0;
/// Ticks between two looks at the effects that show.
const SHOWN_EVERY: u64 = 10;

impl Game {
    /// Gives `grant` to `entity` if it can take hold of it; returns whether it did.
    pub fn give_effect(&mut self, entity: Entity, grant: &EffectGrant) -> bool {
        let survival = Arc::clone(&self.rules.survival);
        let defs = &survival.effects;
        let Some(def) = defs.get(&grant.effect) else {
            return false;
        };
        let is_player = self.ecs.needs.get(entity).is_some();
        let spared = (self.nature_of(entity))
            .is_some_and(|nature| nature.unaffected.contains(&grant.effect))
            || def.harmful && self.is_invulnerable_entity(entity)
            || def.is_curse() && !is_player;
        let Some(effects) = self.ecs.effects.get_mut(entity).filter(|_| !spared) else {
            return false;
        };
        if def.control && effects.any(defs, |def| def.steadies) {
            return false;
        }
        let control = &survival.rules.control;
        let mut grant = grant.clone();
        if def.control && is_player {
            grant.seconds = grant.seconds.min(control.longest);
        }
        let known = effects.has(&grant.effect);
        if !effects.give(&grant) {
            return false;
        }
        effects.cure(&def.ousts);
        if let (true, Some((steadied, respite))) = (def.control, &control.steadied) {
            effects.give(&EffectGrant {
                effect: steadied.clone(),
                seconds: grant.seconds + respite,
                strength: 1.0,
            });
        }
        self.show_effects(entity);
        self.note_lit(entity, &grant);
        if def.bars.contains(&Act::Move) || def.flees {
            self.lose_hold(entity);
        }
        if def.is_curse() && !known {
            self.tell_of_curse("curse-struck", &grant.effect);
        }
        true
    }

    /// What it was doing stops there.
    fn lose_hold(&mut self, entity: Entity) {
        if entity == self.player {
            self.stop_break();
            self.stop_use();
            return;
        }
        let ridden = (self.ecs.mobs.get(entity)).is_some_and(|mob| mob.rider.is_some());
        if !ridden {
            self.hold_mind(entity);
            if let Some(thoughts) = self.ecs.thoughts.get_mut(entity) {
                thoughts.acts = None;
            }
        }
    }

    fn tell_of_curse(&mut self, key: &str, curse: &Identifier) {
        let args = [("effect", curse.translation_key("effect"))];
        (self.messages).push(ServerMessage::Notice(Feedback::ok(key, &args)));
    }

    /// A blow that hurt may leave these.
    pub(in crate::game) fn inflict(
        &mut self,
        target: Entity,
        inflicts: &[Inflict],
        by: Option<Entity>,
    ) {
        for (salt, inflict) in (40..).zip(inflicts) {
            let rolled = self.chance(target, salt).range((0.0, 100.0));
            if rolled < inflict.chance
                && self.give_effect(target, &inflict.grant())
                && let (Some(by), Some(thoughts)) = (by, self.ecs.thoughts.get_mut(target))
            {
                thoughts.dreads = Some(by);
            }
        }
    }

    /// What the blow of the held item leaves.
    pub(in crate::game) fn leave_effects(&mut self, target: Entity) {
        let survival = Arc::clone(&self.rules.survival);
        let held = self.ecs.inventories.get(self.player);
        let held = held.and_then(|inventory| inventory.slots.get(inventory.selected_index()));
        let inflicts = held
            .filter(|stack| !stack.is_broken())
            .and_then(|stack| survival.weapon_effects.get(&stack.item));
        if let Some(inflicts) = inflicts {
            self.inflict(target, inflicts, Some(self.player));
        }
    }

    pub(in crate::game) fn effects_tick(&mut self, entity: Entity, wet: bool) {
        if (self.ecs.effects.get(entity)).is_none_or(|effects| effects.0.is_empty()) {
            return self.show_effects(entity);
        }
        let survival = Arc::clone(&self.rules.survival);
        let Some(effects) = self.ecs.effects.get_mut(entity) else {
            return;
        };
        let healing = effects.healing(&survival.effects);
        let pulses = effects.tick(&survival.effects, wet);
        if self.tick.is_multiple_of(SHOWN_EVERY) {
            self.show_effects(entity);
        }
        for pulse in pulses {
            let health = self.ecs.healths.get_mut(entity);
            let Some(health) = health.filter(|health| !health.is_dead()) else {
                return;
            };
            match pulse {
                EffectPulse::Heal(amount) => {
                    health.heal(amount * healing);
                }
                EffectPulse::Damage {
                    kind,
                    amount,
                    leaves,
                } => {
                    // A weakness or a resistance counts before what is left.
                    let (share, _) = self.answer_to(entity, &kind);
                    let current = self.ecs.healths.get(entity).map_or(0.0, |h| h.current);
                    let most = match leaves > 0.0 {
                        true => (current - leaves) / share.max(f32::EPSILON),
                        false => amount,
                    };
                    self.hurt(entity, &kind, amount.min(most));
                    self.note_burnt(entity, &kind);
                }
            }
        }
    }

    /// Those a creature bears, as the client draws them.
    fn show_effects(&mut self, entity: Entity) {
        let (Some(mob), Some(effects)) =
            (self.ecs.mobs.get_mut(entity), self.ecs.effects.get(entity))
        else {
            return;
        };
        let none = effects.0.is_empty() && mob.bears.iter().all(Option::is_none);
        if !none {
            mob.bears = effects.apparent(&self.rules.survival.effects);
        }
    }

    /// What may lift the curses of a player.
    pub(in crate::game) fn curses_tick(
        &mut self,
        entity: Entity,
        bathing: bool,
        loader: &ColumnLoader,
    ) {
        let survival = Arc::clone(&self.rules.survival);
        let cursed = (self.ecs.effects.get(entity))
            .is_some_and(|effects| effects.any(&survival.effects, |def| def.is_curse()));
        let Some(body) = self.ecs.bodies.get(entity).filter(|_| cursed) else {
            return;
        };
        let middle = body.position + DVec3::Y * (body.stature.height / 2.0);
        let comfort = Comfort {
            warmth: self.heat_near(entity, middle, loader),
            bathing,
            rested: false,
        };
        self.lift_curses(entity, comfort);
    }

    pub(in crate::game) fn lift_curses(&mut self, entity: Entity, comfort: Comfort) {
        let survival = Arc::clone(&self.rules.survival);
        let effects = self.ecs.effects.get_mut(entity);
        let lifted = effects.map_or_else(Vec::new, |e| e.lift(&survival.effects, comfort));
        for curse in lifted {
            self.tell_of_curse("curse-lifted", &curse);
        }
    }

    /// It was hurt: what ends then is over (sleep).
    pub(in crate::game) fn wake_with_pain(&mut self, entity: Entity) {
        if let Some(effects) = self.ecs.effects.get_mut(entity) {
            effects.end(&self.rules.survival.effects, |def| def.ends_when_hurt);
        }
    }

    /// Nothing harmful stays on who nothing hurts any more (creative, spectator).
    pub(in crate::game) fn shed_harm(&mut self, entity: Entity) {
        if let Some(effects) = self.ecs.effects.get_mut(entity) {
            effects.end(&self.rules.survival.effects, |def| {
                def.harmful || def.steadies
            });
        }
    }

    /// Whether an effect keeps `entity` from doing this.
    pub(in crate::game) fn is_barred(&self, entity: Entity, act: Act) -> bool {
        (self.ecs.effects.get(entity))
            .is_some_and(|effects| effects.bars(&self.rules.survival.effects, act))
    }

    /// The player, or what carries them, cannot move.
    pub(in crate::game) fn is_rooted(&self, entity: Entity) -> bool {
        let mount = self.ecs.mounts.get(entity).copied();
        [Some(entity), mount]
            .into_iter()
            .flatten()
            .any(|body| self.is_barred(body, Act::Move))
    }

    /// The share of its speed the effects leave or add.
    pub(in crate::game) fn pace_of(&self, entity: Entity) -> f32 {
        (self.ecs.effects.get(entity)).map_or(1.0, |effects| {
            (effects.speed(&self.rules.survival.effects)).max(LEAST_PACE)
        })
    }

    pub(in crate::game) fn healing_share(&self, entity: Entity) -> f32 {
        (self.ecs.effects.get(entity))
            .map_or(1.0, |effects| effects.healing(&self.rules.survival.effects))
    }

    /// The share of the usual distance from which `watcher` notices `entity`. A disguise
    /// and an effect that hides are one thing: the better one counts. Neither makes who
    /// already follows it lose sight of it, nor hides what it rides.
    pub(in crate::game) fn exposure(&self, watcher: Entity, entity: Entity, followed: bool) -> f64 {
        let (hides, betrays) = (self.ecs.effects.get(entity)).map_or((1.0, 1.0), |effects| {
            effects.noticed(&self.rules.survival.effects)
        });
        let hidden = match followed || self.ecs.mounts.get(entity).is_some() {
            true => 1.0,
            false => f64::from(hides).min(self.unmasked(watcher, entity)),
        };
        hidden * f64::from(betrays)
    }

    /// Its mind decides nothing there: on a leash, or something keeps it from it.
    pub(in crate::game) fn is_held_from(&self, entity: Entity, channel: Channel) -> bool {
        match channel {
            Channel::Moves => self.is_led(entity) || self.is_barred(entity, Act::Move),
            Channel::Acts => self.is_barred(entity, Act::Strike),
        }
    }

    /// Scared out of its wits, it runs from who did it, or from the player.
    pub(in crate::game) fn runs_scared(&mut self, entity: Entity) -> bool {
        let defs = &self.rules.survival.effects;
        let scared = (self.ecs.effects.get(entity))
            .is_some_and(|effects| effects.any(defs, |def| def.flees));
        if !scared || self.is_barred(entity, Act::Move) || self.is_led(entity) {
            return false;
        }
        let dreads = self.ecs.thoughts.get(entity).and_then(|t| t.dreads);
        let place = |body: Entity| self.ecs.bodies.get(body).map(|body| body.position);
        if let Some(from) = dreads.and_then(place).or_else(|| place(self.player)) {
            let distance = SCARED_AWAY;
            self.mob_go(entity, Aim::Away { from, distance }, true);
        }
        true
    }
}

#[cfg(test)]
#[allow(clippy::unwrap_used)]
#[path = "effects_tests.rs"]
mod tests;
