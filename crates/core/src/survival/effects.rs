//! Status effects on a body. An effect never adds up with itself: the strongest given is
//! in force, a weaker one that lasts longer waits for its turn, and all of them run out
//! together. Of different effects that change one thing, the strongest counts too.

use super::status::{Act, EffectGrant, Remedy, StatusEffectDef};
use crate::content::TICKS_PER_SECOND;
use crate::id::Identifier;
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

/// Of one effect, in force or waiting.
const MOST: usize = 4;

pub type EffectDefs = BTreeMap<Identifier, StatusEffectDef>;

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ActiveEffect {
    pub effect: Identifier,
    pub strength: f32,
    pub ticks_left: u32,
    /// Ticks since it began, for what it does every so often.
    #[serde(default)]
    pub age: u32,
    /// Points a shield took, or ticks of its remedy a curse had.
    #[serde(default)]
    pub spent: f32,
}

/// What an effect does this tick.
#[derive(Debug, Clone, PartialEq)]
pub enum EffectPulse {
    Heal(f32),
    Damage {
        kind: Identifier,
        amount: f32,
        /// Health it does not go below.
        leaves: f32,
    },
}

/// What may lift a curse, this tick.
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct Comfort {
    /// Degrees the sources of heat around add.
    pub warmth: f32,
    pub bathing: bool,
    /// A night just ended in bed.
    pub rested: bool,
}

/// For each effect, the one in force comes before those that wait, the strongest first.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(transparent)]
pub struct StatusEffects(pub Vec<ActiveEffect>);

impl StatusEffects {
    /// Gives `grant`; returns whether it changed anything: one both weaker and shorter
    /// than what is there does not.
    pub fn give(&mut self, grant: &EffectGrant) -> bool {
        let ticks = (grant.seconds * TICKS_PER_SECOND as f32).round().max(1.0) as u32;
        let same = |e: &ActiveEffect| e.effect == grant.effect;
        let known = || self.0.iter().filter(|e| same(e));
        if known().any(|e| e.strength >= grant.strength && e.ticks_left >= ticks) {
            return false;
        }
        // Given again in time, what it does every so often goes on.
        let age = known().next().map_or(0, |e| e.age);
        (self.0).retain(|e| !same(e) || e.strength > grant.strength || e.ticks_left > ticks);
        let stronger = |e: &ActiveEffect| same(e) && e.strength > grant.strength;
        let at = self.0.iter().rposition(stronger).map_or_else(
            || self.0.iter().position(same).unwrap_or(self.0.len()),
            |last| last + 1,
        );
        let new = ActiveEffect {
            effect: grant.effect.clone(),
            strength: grant.strength,
            ticks_left: ticks,
            age,
            spent: 0.0,
        };
        self.0.insert(at, new);
        if self.0.iter().filter(|e| same(e)).count() > MOST
            && let Some(weakest) = self.0.iter().rposition(same)
        {
            self.0.remove(weakest);
        }
        true
    }

    /// Those in force: one of each effect.
    pub fn in_force(&self) -> impl Iterator<Item = &ActiveEffect> {
        (self.0.iter().enumerate())
            .filter(|&(index, e)| !self.0[..index].iter().any(|other| other.effect == e.effect))
            .map(|(_, e)| e)
    }

    fn defined<'a>(
        &'a self,
        defs: &'a EffectDefs,
    ) -> impl Iterator<Item = (&'a ActiveEffect, &'a StatusEffectDef)> {
        self.in_force()
            .filter_map(|active| Some((active, defs.get(&active.effect)?)))
    }

    /// Ends the effects named; returns whether one was there.
    pub fn cure(&mut self, effects: &[Identifier]) -> bool {
        let before = self.0.len();
        self.0.retain(|e| !effects.contains(&e.effect));
        self.0.len() != before
    }

    /// Ends those `ended` holds for; returns whether one was there.
    pub fn end(&mut self, defs: &EffectDefs, ended: impl Fn(&StatusEffectDef) -> bool) -> bool {
        let before = self.0.len();
        (self.0).retain(|e| !defs.get(&e.effect).is_some_and(&ended));
        self.0.len() != before
    }

    pub fn has(&self, effect: &Identifier) -> bool {
        self.0.iter().any(|e| &e.effect == effect)
    }

    /// What it does every so often starts over: something else does it meanwhile (flames
    /// around a burning body).
    pub fn hold_back(&mut self, effect: &Identifier) {
        for active in self.0.iter_mut().filter(|e| e.effect == *effect) {
            active.age = 0;
        }
    }

    /// One tick: what each effect does now, then the ended ones go. In water, those that
    /// end in water end. Effects whose pack is gone end at once; curses do not wear off.
    pub fn tick(&mut self, defs: &EffectDefs, in_water: bool) -> Vec<EffectPulse> {
        if self.0.is_empty() {
            return Vec::new();
        }
        for active in &mut self.0 {
            match defs.get(&active.effect) {
                None => active.ticks_left = 0,
                Some(def) if in_water && def.ends_in_water => active.ticks_left = 0,
                Some(def) => {
                    active.age = active.age.wrapping_add(1);
                    active.ticks_left -= u32::from(!def.is_curse() && active.ticks_left > 0);
                }
            }
        }
        let due = |age: u32, every: u16| age.is_multiple_of(u32::from(every.max(1)));
        let mut pulses = Vec::new();
        for (active, def) in self.defined(defs) {
            if in_water && def.ends_in_water {
                continue;
            }
            if let Some(heal) = def.heal.filter(|heal| due(active.age, heal.every)) {
                pulses.push(EffectPulse::Heal(heal.amount * active.strength));
            }
            if let Some(hurt) = def
                .damage
                .as_ref()
                .filter(|hurt| due(active.age, hurt.every))
            {
                pulses.push(EffectPulse::Damage {
                    kind: hurt.kind.clone(),
                    amount: hurt.amount * active.strength,
                    leaves: hurt.leaves,
                });
            }
        }
        self.0.retain(|e| e.ticks_left > 0);
        pulses
    }

    /// What the effects give to `stat`: of those giving it, only the strongest counts.
    pub fn stat(&self, defs: &EffectDefs, stat: &Identifier) -> f32 {
        self.defined(defs)
            .filter_map(|(active, def)| {
                let (_, value) = def.stats.iter().find(|(id, _)| id == stat)?;
                Some(value * active.strength)
            })
            .fold(0.0, f32::max)
    }

    /// Share of the walking speed: the worst that slows times the best that speeds up.
    pub fn speed(&self, defs: &EffectDefs) -> f32 {
        let (slows, hastens) = self.shares(defs, StatusEffectDef::speed_at);
        slows * hastens
    }

    /// Share of the healing received.
    pub fn healing(&self, defs: &EffectDefs) -> f32 {
        let (less, more) = self.shares(defs, StatusEffectDef::healing_at);
        less * more
    }

    /// Shares of the distance from which it is noticed: what hides it best, and what
    /// betrays it most.
    pub fn noticed(&self, defs: &EffectDefs) -> (f32, f32) {
        self.shares(defs, StatusEffectDef::noticed_at)
    }

    /// The lowest under 1 and the highest above.
    fn shares(
        &self,
        defs: &EffectDefs,
        of: fn(&StatusEffectDef, f32) -> Option<f32>,
    ) -> (f32, f32) {
        let shares = (self.defined(defs)).filter_map(|(active, def)| of(def, active.strength));
        shares.fold((1.0, 1.0), |(worst, best), share| {
            (worst.min(share), best.max(share))
        })
    }

    /// Whether it cannot `act` now.
    pub fn bars(&self, defs: &EffectDefs, act: Act) -> bool {
        self.any(defs, |def| def.bars.contains(&act))
    }

    pub fn any(&self, defs: &EffectDefs, is: impl Fn(&StatusEffectDef) -> bool) -> bool {
        self.defined(defs).any(|(_, def)| is(def))
    }

    /// The places in `defs` of the first effects that show on a body.
    pub fn apparent<const MOST: usize>(&self, defs: &EffectDefs) -> [Option<u8>; MOST] {
        let mut places = (self.defined(defs))
            .filter(|(_, def)| def.shows())
            .filter_map(|(active, _)| defs.keys().position(|id| *id == active.effect))
            .filter_map(|place| u8::try_from(place).ok());
        std::array::from_fn(|_| places.next())
    }

    /// Of `amount`, what the shields let through; those that took all they could are over.
    pub fn absorb(&mut self, defs: &EffectDefs, amount: f32) -> f32 {
        let mut left = amount;
        for active in &mut self.0 {
            let Some(points) = defs.get(&active.effect).and_then(|def| def.shield) else {
                continue;
            };
            let holds = (points * active.strength - active.spent).max(0.0);
            let taken = left.min(holds);
            active.spent += taken;
            left -= taken;
            if taken >= holds {
                active.ticks_left = 0;
            }
        }
        self.0.retain(|e| e.ticks_left > 0);
        left
    }

    /// One tick of what may lift a curse; those lifted.
    pub fn lift(&mut self, defs: &EffectDefs, comfort: Comfort) -> Vec<Identifier> {
        let mut lifted = Vec::new();
        for active in &mut self.0 {
            let Some(remedies) = defs.get(&active.effect).and_then(|def| def.curse.as_ref()) else {
                continue;
            };
            let under_way = remedies.iter().find_map(|remedy| match *remedy {
                Remedy::Night => comfort.rested.then_some(0.0),
                Remedy::Warmth { seconds, degrees } => {
                    (comfort.warmth >= degrees).then_some(seconds)
                }
                Remedy::Bath(seconds) => comfort.bathing.then_some(seconds),
            });
            active.spent = under_way.map_or(0.0, |_| active.spent + 1.0);
            if under_way.is_some_and(|s| active.spent >= s * TICKS_PER_SECOND as f32) {
                lifted.push(active.effect.clone());
            }
        }
        self.cure(&lifted);
        lifted
    }
}

#[cfg(test)]
#[allow(clippy::unwrap_used)]
#[path = "effects_tests.rs"]
mod tests;
