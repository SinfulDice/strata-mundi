//! `/effect give|clear me|near [effect] [seconds] [strength]`: on the player, or on the
//! creature nearest to them.

use super::{Console, identifier};
use crate::ecs::Entity;
use strata_core::survival::{EffectGrant, Inflict};
use strata_protocol::commands::Feedback;

/// How far the nearest creature may be, in blocks.
const NEAR: f64 = 16.0;
const SECONDS: f32 = 30.0;

impl Console<'_> {
    pub(super) fn effect(&mut self, args: &[&str]) -> Option<Feedback> {
        let (&verb, args) = args.split_first()?;
        let (&who, args) = args.split_first()?;
        let whom = match who {
            "me" => Some(self.game.player),
            "near" => self.nearest_creature(),
            _ => return None,
        };
        let Some(whom) = whom else {
            return Some(Feedback::error("command-effect-nobody", &[]));
        };
        match (verb, args) {
            ("give", [effect, rest @ ..]) => {
                let number = |at: usize, default: f32| {
                    (rest.get(at)).map_or(Some(default), |typed| typed.parse().ok())
                };
                let given = Inflict {
                    effect: identifier(effect)?,
                    seconds: number(0, SECONDS)?,
                    strength: number(1, 1.0)?,
                    chance: 100.0,
                };
                (rest.len() <= 2 && given.is_right()).then(|| self.give_to(whom, &given.grant()))
            }
            ("clear", []) => {
                let effects = self.game.ecs.effects.get_mut(whom)?;
                effects.0.clear();
                Some(Feedback::ok("command-effect-cleared", &[]))
            }
            ("clear", [effect]) => {
                let effect = identifier(effect)?;
                let effects = self.game.ecs.effects.get_mut(whom)?;
                let name = [("effect", effect.translation_key("effect"))];
                Some(match effects.cure(&[effect]) {
                    true => Feedback::ok("command-effect-ended", &name),
                    false => Feedback::error("command-effect-absent", &[]),
                })
            }
            _ => None,
        }
    }

    fn give_to(&mut self, whom: Entity, grant: &EffectGrant) -> Feedback {
        if !self.content.survival.effects.contains_key(&grant.effect) {
            let unknown = [("effect", grant.effect.to_string())];
            return Feedback::error("command-effect-unknown", &unknown);
        }
        match self.game.give_effect(whom, grant) {
            true => {
                let name = [("effect", grant.effect.translation_key("effect"))];
                Feedback::ok("command-effect-given", &name)
            }
            false => Feedback::error("command-effect-refused", &[]),
        }
    }

    fn nearest_creature(&self) -> Option<Entity> {
        let ecs = &self.game.ecs;
        let from = self.game.player_body()?.position;
        let away = |entity| {
            let body = ecs.bodies.get(entity)?;
            Some(body.position.distance(from)).filter(|away| *away <= NEAR)
        };
        (ecs.mobs.iter())
            .filter_map(|(entity, _)| Some((away(entity)?, entity)))
            .min_by(|(a, _), (b, _)| a.total_cmp(b))
            .map(|(_, entity)| entity)
    }
}

#[cfg(test)]
#[path = "effect_tests.rs"]
mod tests;
