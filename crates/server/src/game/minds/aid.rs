//! What creatures do for others: healing them and the like, drawing foes on themselves,
//! bringing back what lies around.

use super::{Game, Me, ticks};
use crate::ecs::{Aim, Entity, Known, Plan, Rearing, Thoughts, Travel};
use glam::DVec3;
use strata_core::companion::Order;
use strata_core::companion_gear::CreatureStat;
use strata_core::id::Identifier;
use strata_core::inventory::ItemStack;
use strata_core::mind::{Bless, Fetch, Mind, Taunt, Who, look_angles};
use strata_protocol::EntityAction;

/// Ticks between two looks around for things to bring back.
const LOOKS_EVERY: u64 = 10;
/// Kinds of things its owner has no room for that it looks at, at most.
const MOST_KINDS: usize = 12;
/// From here it takes a thing up, in blocks beyond its own half-width, or gives it.
const PICKS: f64 = 0.8;
const GIVES: f64 = 2.0;
/// Seconds after which it gives up a thing, or carrying it.
const LONGEST: f32 = 15.0;
/// Seconds without a way to its owner after which it gives up too.
const CUT: f32 = 4.0;
/// Seconds it lets be a thing it could not get to, or bring.
const BEYOND: f32 = 30.0;

/// Help someone got: not the same again before then.
#[derive(Debug)]
pub struct Blessing {
    whom: Entity,
    effect: Identifier,
    until: u64,
}

impl Game {
    fn those_near<'a>(
        &'a self,
        me: &'a Me,
        mind: &'a Mind,
        thoughts: &'a Thoughts,
        (whom, within): (&'a [Who], f64),
    ) -> impl Iterator<Item = &'a Known> {
        (thoughts.known.iter()).filter(move |known| {
            known.visible
                && me.away_from(known.at) <= within
                && (whom.iter()).any(|&who| self.is_one(me, mind, thoughts, known.entity, who))
        })
    }

    /// A tame one helps as long as it goes along.
    pub(super) fn may_help(&self, me: &Me) -> bool {
        !self.is_tame(me.entity) || self.is_active(me.entity)
    }

    /// Those it would do good to: hurt, and without that effect as strong already.
    pub(super) fn in_need(
        &self,
        me: &Me,
        mind: &Mind,
        thoughts: &Thoughts,
        bless: &Bless,
    ) -> Vec<Entity> {
        let around = (bless.whom.as_slice(), bless.within);
        let near = self.those_near(me, mind, thoughts, around);
        let comrades = (bless.whom.contains(&Who::Comrade))
            .then(|| self.comrades_near(me, bless.within))
            .into_iter()
            .flatten();
        let needs = |entity: &Entity| {
            let health = self.ecs.healths.get(*entity);
            let hurt =
                health.is_some_and(|health| health.current / health.max.max(1.0) < bless.below);
            let served = self.ecs.effects.get(*entity).is_some_and(|effects| {
                let same = |one: &&_| {
                    let one: &strata_core::survival::ActiveEffect = one;
                    one.effect == bless.effect && one.strength >= bless.strength
                };
                effects.0.iter().find(same).is_some()
            });
            hurt && !served && !self.is_blessed(*entity, &bless.effect)
        };
        (near.map(|known| known.entity).chain(comrades))
            .filter(needs)
            .collect()
    }

    fn is_blessed(&self, one: Entity, effect: &Identifier) -> bool {
        let mut blessings = self.blessings.iter();
        blessings.any(|b| b.whom == one && b.effect == *effect && self.tick < b.until)
    }

    /// It needs no look at them: they answer each other.
    fn comrades_near(&self, me: &Me, within: f64) -> Vec<Entity> {
        (self.ecs.mobs.iter())
            .filter(|(_, mob)| mob.rearing.tame)
            .map(|(entity, _)| entity)
            .filter(|&other| self.are_comrades(me.entity, other))
            .filter(|&other| {
                let body = self.ecs.bodies.get(other);
                body.is_some_and(|body| me.away_from(body.position) <= within)
            })
            .collect()
    }

    pub(super) fn bless(
        &mut self,
        me: &Me,
        mind: &Mind,
        thoughts: &Thoughts,
        bless: &Bless,
    ) -> bool {
        let hurt = self.in_need(me, mind, thoughts, bless);
        let mut grant = bless.grant();
        grant.seconds = self.geared(me.entity, CreatureStat::Healing, grant.seconds);
        if !hurt.is_empty() {
            self.learn_of(me.entity, Rearing::HEALS);
            self.mob_acted(me.entity, EntityAction::Help);
        }
        // Not again while what it gave lasts, however long its equipment makes that.
        let until = self.tick + ticks(bless.rest.max(grant.seconds));
        let now = self.tick;
        self.blessings.retain(|blessing| now < blessing.until);
        for whom in hurt {
            self.blessings.push(Blessing {
                whom,
                effect: bless.effect.clone(),
                until,
            });
            if let Some(effects) = self.ecs.effects.get_mut(whom) {
                effects.give(&grant);
            }
        }
        true
    }

    /// Those near that nobody draws on themselves yet.
    pub(super) fn unprovoked(
        &self,
        me: &Me,
        mind: &Mind,
        thoughts: &Thoughts,
        taunt: &Taunt,
    ) -> Vec<Entity> {
        let around = (taunt.whom.as_slice(), taunt.within);
        self.those_near(me, mind, thoughts, around)
            .map(|known| known.entity)
            .filter(|&foe| {
                (self.ecs.thoughts.get(foe)).is_some_and(|thoughts| {
                    thoughts.provoker(self.tick).is_none() && self.tick >= thoughts.unmoved_until
                })
            })
            .collect()
    }

    pub(super) fn taunt(
        &mut self,
        me: &Me,
        mind: &Mind,
        thoughts: &Thoughts,
        taunt: &Taunt,
    ) -> bool {
        let foes = self.unprovoked(me, mind, thoughts, taunt);
        let Some(here) = self.known_now(me.entity).filter(|_| !foes.is_empty()) else {
            return true;
        };
        let seconds = self.geared(me.entity, CreatureStat::Taunt, taunt.seconds);
        let until = self.tick + ticks(seconds);
        let unmoved_until = self.tick + ticks(taunt.rest.max(seconds));
        self.learn_of(me.entity, Rearing::TAUNTS);
        for foe in foes {
            if let Some(thoughts) = self.ecs.thoughts.get_mut(foe) {
                thoughts.provoked = Some((me.entity, until));
                thoughts.unmoved_until = unmoved_until;
                thoughts.known.retain(|known| known.entity != me.entity);
                thoughts.known.push(here);
            }
        }
        self.mob_acted(me.entity, EntityAction::Taunt);
        true
    }

    fn carried_by(&self, one: Entity) -> Option<Entity> {
        let mut drops = self.ecs.drops.iter();
        drops.find_map(|(entity, drop)| (drop.carrier == Some(one)).then_some(entity))
    }

    pub(super) fn may_fetch(
        &self,
        me: &Me,
        thoughts: &Thoughts,
        fetch: &Fetch,
        goes_on: bool,
    ) -> bool {
        let turn = self.tick.wrapping_add(me.entity.index() as u64);
        goes_on || turn % LOOKS_EVERY < 2 && self.find_loot(me, thoughts, fetch).is_some()
    }

    /// The nearest thing its owner did not throw away and has room for.
    fn find_loot(&self, me: &Me, thoughts: &Thoughts, fetch: &Fetch) -> Option<Entity> {
        let owner = self
            .owner_of(me.entity)
            .filter(|&owner| self.is_there(owner))?;
        let place = self.ecs.bodies.get(owner)?.position;
        let goes = matches!(self.order_of(me.entity), Order::Follow | Order::Defend);
        if !goes || !self.is_companion(me.entity) || !self.is_calm() {
            return None;
        }
        let beyond = |thing: Entity| {
            let mut beyond = thoughts.beyond.iter();
            beyond.any(|&(one, until)| one == thing && self.tick < until)
        };
        let range = self.geared(me.entity, CreatureStat::Range, fetch.range as f32);
        let range = f64::from(range);
        let mut near: Vec<_> = (self.ecs.drops.iter())
            .filter(|&(entity, _)| !beyond(entity))
            .filter(|(_, drop)| !drop.thrown && drop.carrier.is_none() && drop.pickup_delay == 0)
            .filter_map(|(entity, drop)| {
                let at = drop.body.position;
                let away = me.away_from(at);
                let near = away <= range && place.distance(at) <= range;
                near.then_some((away, entity, &drop.stack))
            })
            .collect();
        near.sort_by(|a, b| a.0.total_cmp(&b.0).then(a.1.cmp(&b.1)));
        let mut refused: Vec<&ItemStack> = Vec::new();
        for (_, entity, stack) in near {
            if refused.iter().any(|other| other.stacks_with(stack)) {
                continue;
            }
            if self.has_room_for(owner, stack) {
                return Some(entity);
            }
            refused.push(stack);
            if refused.len() == MOST_KINDS {
                break;
            }
        }
        None
    }

    /// One thing at a time: it goes to it, takes it up, and gives it to its owner. What it
    /// carries stays an item of the world: nothing is lost or made twice, whatever happens
    /// to either. Whether it is over.
    pub(super) fn fetch(
        &mut self,
        me: &Me,
        thoughts: &mut Thoughts,
        plan: &mut Plan,
        fetch: &Fetch,
    ) -> bool {
        let until = *plan.until.get_or_insert(self.tick + ticks(LONGEST));
        let late = self.tick >= until;
        if let Some(thing) = self.carried_by(me.entity) {
            // Its owner may only be jumping, or on a ladder for a moment.
            if !self.is_cut_from_owner(me, fetch.run) {
                plan.next = self.tick + ticks(CUT);
            }
            let gives_up = late || self.tick >= plan.next;
            if gives_up {
                thoughts.let_be(thing, self.tick, self.tick + ticks(BEYOND));
            }
            return gives_up || self.give_to_owner(me, thing);
        }
        let thing = plan.whom.filter(|&thing| {
            (self.ecs.drops.get(thing)).is_some_and(|drop| drop.carrier.is_none())
        });
        let Some(thing) = thing.or_else(|| self.find_loot(me, thoughts, fetch)) else {
            return true;
        };
        plan.whom = Some(thing);
        let Some(drop) = self.ecs.drops.get_mut(thing) else {
            return true;
        };
        let at = drop.body.position;
        let reach = me.body.stature.width / 2.0 + PICKS;
        if me.away_from(at) <= reach {
            drop.carrier = Some(me.entity);
            plan.until = Some(self.tick + ticks(LONGEST));
            plan.next = self.tick + ticks(CUT);
            return false;
        }
        self.look_at(me.entity, Some(look_angles(at - me.body.eyes())));
        let gives_up = late || self.go_to(me, at, (reach * 0.8, fetch.run));
        if gives_up {
            thoughts.let_be(thing, self.tick, self.tick + ticks(BEYOND));
        }
        gives_up
    }

    /// Whether it cannot get there.
    fn go_to(&mut self, me: &Me, at: DVec3, (within, run): (f64, bool)) -> bool {
        self.mob_go(me.entity, Aim::Place { at, within }, run);
        let travel = self.mob_travel(me.entity);
        matches!(travel, Travel::Partial | Travel::Blocked)
    }

    /// Goes to its owner with what it carries; whether they cannot be reached.
    fn is_cut_from_owner(&mut self, me: &Me, run: bool) -> bool {
        match self.place_of_owner(me) {
            Some(place) if me.away_from(place) > GIVES => self.go_to(me, place, (GIVES * 0.8, run)),
            _ => false,
        }
    }

    fn place_of_owner(&self, me: &Me) -> Option<DVec3> {
        let owner = self.owner_of(me.entity)?;
        let body = self.ecs.bodies.get(owner)?;
        self.is_there(owner).then_some(body.position)
    }

    /// Whether it is over: given, or its owner is gone.
    fn give_to_owner(&mut self, me: &Me, thing: Entity) -> bool {
        let place = self.place_of_owner(me);
        if place.is_some_and(|place| me.away_from(place) > GIVES) {
            return false;
        }
        if place.is_some() {
            self.learn_of(me.entity, Rearing::FETCHES);
            self.collect_drop(thing);
        }
        true
    }

    /// What it carries falls where it is.
    pub(super) fn drop_load(&mut self, one: Entity) {
        if let Some(thing) = self.carried_by(one)
            && let Some(drop) = self.ecs.drops.get_mut(thing)
        {
            drop.carrier = None;
        }
    }
}
