//! What creatures decide. Those whose turn it is (`Game::thinkers`) perceive what is around
//! them (`perceive`), weigh the behaviours of their mind (`strata_core::mind`), then go on
//! with the best one of each channel: a way to move (all other modules) and a blow
//! or a shot (`fight`). Nothing here knows any species.
//!
//! A new brick: a variant of `Brick` with what is wrong in it, then in `bricks` when it
//! makes sense and what it does.

mod aid;
mod bricks;
mod calm;
mod chase;
mod fight;
mod flight;
mod graze;
mod herd;
mod light;
mod noises;
mod nurture;
mod perceive;
mod perch;
mod pounce;
mod prey;
mod roost;
mod searches;
mod shelter;
mod sleep;
mod swell;
mod swoop;
mod whom;

pub use aid::Blessing;
pub(in crate::game) use fight::Blow;
pub use graze::Bite;
pub use light::Glimpses;
pub use noises::Noises;
pub(in crate::game) use perceive::{MobGrid, by_cell, within};
pub use searches::Searches;

use super::Game;
use crate::clock::TICKS_PER_SECOND;
use crate::ecs::{Doing, Entity, MoveIntent, Peril, Thoughts};
use crate::loader::ColumnLoader;
use glam::DVec3;
use perceive::Rays;
use std::sync::Arc;
use strata_core::content::Movement;
use strata_core::coords::{BlockPos, SECTION_SIZE};
use strata_core::mind::{Behavior, Channel, Condition, Going, Mind, Seconds, Senses, choose};
use strata_core::physics::Body;
use strata_core::rng::Rng;

/// Ticks during which a behaviour that has just begun is hardly given up.
const FRESH: u64 = 20;
/// Seconds of peace once the world around the player is there.
const PEACE: f32 = 3.0;
/// Daylight between night and day, and how much later or earlier it is for some.
const DUSK: f32 = 0.5;
const EARLY: f32 = 0.15;

/// The creature thinking, as it is now.
struct Me {
    entity: Entity,
    body: Body,
    /// Where it looks: yaw and pitch.
    look: [f32; 2],
    /// Share of its health left.
    health: f32,
    peril: Option<Peril>,
    /// Those of its species, duller asleep.
    senses: Senses,
    /// Who its legs were after until now.
    after: Option<Entity>,
    /// Moves up and down as it likes: heights count in distances.
    free: bool,
}

impl Me {
    fn away_from(&self, place: DVec3) -> f64 {
        self.body.position.distance(place)
    }

    /// The distance left to go, as ways measure it: on the ground, along it.
    fn way_from(&self, place: DVec3) -> f64 {
        let offset = place - self.body.position;
        if self.free {
            offset
        } else {
            offset.with_y(0.0)
        }
        .length()
    }
}

pub(in crate::game) fn ticks(seconds: f32) -> u64 {
    (seconds * TICKS_PER_SECOND as f32).round() as u64
}

impl Game {
    pub(super) fn minds_tick(&mut self, loader: &ColumnLoader) {
        self.watch_arrival(loader);
        if !self.thinking {
            return;
        }
        let mut thinkers = self.thinkers();
        // Who had no turn to look or to search comes first.
        thinkers.sort_unstable();
        let turn = usize::from(!self.tick.is_multiple_of(2));
        let first = (self.glimpses.unseeing[turn].take())
            .and_then(|entity| thinkers.iter().position(|&thinker| thinker >= entity));
        thinkers.rotate_left(first.unwrap_or(0));
        let mut rays = Rays::default();
        self.searches = Searches::of_a_tick();
        for entity in thinkers {
            self.think(entity, loader, &mut rays);
        }
        self.glimpses.unseeing[turn] = rays.refused.or(self.searches.refused());
        self.noises.fade(self.tick);
        self.forget_glimpses();
    }

    /// Creatures leave the player in peace while the world around them comes to their
    /// screen, and a moment more.
    fn watch_arrival(&mut self, loader: &ColumnLoader) {
        let Some(at) = (self.player_body().filter(|_| self.arriving)).map(|body| body.position)
        else {
            return;
        };
        let size = f64::from(SECTION_SIZE);
        let shown = [-size, 0.0, size].into_iter().all(|x| {
            [-size, 0.0, size].into_iter().all(|z| {
                let place = (at + DVec3::new(x, 0.0, z)).floor().as_ivec3();
                let pos = BlockPos::new(place.x, 0, place.z);
                loader.is_sent(pos.column()) || !pos.is_valid(self.border)
            })
        });
        if shown {
            self.arriving = false;
            self.settled_from = self.tick + ticks(PEACE);
        }
    }

    fn think(&mut self, entity: Entity, loader: &ColumnLoader, rays: &mut Rays) {
        let kind = self.ecs.mobs.get(entity).map(|mob| mob.kind);
        let species = kind.and_then(|kind| self.rules.entity(kind));
        let (Some(mind), Some(mut me)) = (species.and_then(|s| s.mind.clone()), self.me(entity))
        else {
            return;
        };
        let Some(thoughts) = self.ecs.thoughts.get_mut(entity) else {
            return;
        };
        let ridden = (self.ecs.mobs.get(entity)).is_some_and(|mob| mob.rider.is_some());
        if thoughts.ordered || ridden || self.runs_scared(entity) {
            return;
        }
        let Some(thoughts) = self.ecs.thoughts.get_mut(entity) else {
            return;
        };
        let mut thoughts = std::mem::take(thoughts);
        thoughts.paused.resize(mind.behaviors.len(), 0);
        me.senses = mind.senses.dulled(thoughts.asleep);
        self.perceive(&me, &mind, &mut thoughts, (loader, rays));
        self.count_kin(&me, &mind, &mut thoughts, rays);
        self.feel_the_sky(&me, &mind, &mut thoughts, loader);
        for channel in Channel::ALL {
            if self.is_held_from(entity, channel) {
                continue;
            }
            let moves = thoughts.moves.as_ref();
            me.after = moves.and_then(|doing| doing.plan.whom);
            self.decide(&me, &mind, &mut thoughts, channel, loader);
            self.go_on(&me, &mind, &mut thoughts, channel, loader);
        }
        thoughts.last = self.tick;
        self.ecs.thoughts.insert(entity, thoughts);
    }

    fn me(&self, entity: Entity) -> Option<Me> {
        let (mob, body) = (self.ecs.mobs.get(entity)?, self.ecs.bodies.get(entity)?);
        let health = self.ecs.healths.get(entity)?;
        let look = self.ecs.intents.get(entity).and_then(|intent| intent.look);
        Some(Me {
            entity,
            body: *body,
            look: look.unwrap_or([mob.yaw, 0.0]),
            health: health.current / health.max.max(1.0),
            peril: mob.peril,
            senses: Senses::default(),
            after: None,
            free: (self.mob_def(entity)).is_some_and(|def| def.movement != Movement::Land),
        })
    }

    fn decide(
        &mut self,
        me: &Me,
        mind: &Arc<Mind>,
        thoughts: &mut Thoughts,
        channel: Channel,
        loader: &ColumnLoader,
    ) {
        let now = self.tick;
        let current = thoughts.doing(channel).as_ref();
        let going = current.map(|doing| Going {
            index: doing.index,
            fresh: now.saturating_sub(doing.since) < FRESH,
        });
        let scores: Vec<(usize, f32)> = (mind.behaviors.iter().enumerate())
            .filter(|(_, (_, behavior))| behavior.does.channel() == channel)
            .map(|(index, (_, behavior))| {
                let goes_on = going.is_some_and(|going| going.index == index);
                let rested = goes_on || thoughts.paused.get(index).is_none_or(|&t| now >= t);
                let makes_sense = rested
                    && self.allows(me, mind, thoughts, behavior)
                    && self.makes_sense(me, mind, thoughts, (&behavior.does, goes_on), loader);
                (index, if makes_sense { behavior.weight } else { 0.0 })
            })
            .collect();
        let chosen = choose(scores, going);
        if chosen != going.map(|going| going.index) {
            self.leave(me, mind, thoughts, channel);
            self.alarm(me, mind, thoughts, chosen);
            *thoughts.doing(channel) = chosen.map(|index| Doing {
                index,
                since: now,
                ..Doing::default()
            });
        }
    }

    fn leave(&mut self, me: &Me, mind: &Mind, thoughts: &mut Thoughts, channel: Channel) {
        let Some(doing) = thoughts.doing(channel).take() else {
            return;
        };
        let pause = mind.behaviors.get(doing.index).map(|(_, b)| b.pause);
        let until = self.tick + self.draw(me.entity, 1, pause.unwrap_or_default());
        if let Some(paused) = thoughts.paused.get_mut(doing.index) {
            *paused = until;
        }
        if channel == Channel::Moves {
            self.hold_breath(me.entity, false);
            self.drop_load(me.entity);
            self.mob_stop(me.entity);
            self.steer(me.entity, MoveIntent::default());
            self.look_at(me.entity, None);
            self.lie(me.entity, None);
            thoughts.asleep = None;
        }
    }

    /// Its legs go where they are taken: what it was doing stops there, and it wakes.
    pub(in crate::game) fn hold_mind(&mut self, entity: Entity) {
        self.hold_breath(entity, false);
        self.drop_load(entity);
        self.mob_stop(entity);
        self.steer(entity, MoveIntent::default());
        self.look_at(entity, None);
        self.lie(entity, None);
        if let Some(thoughts) = self.ecs.thoughts.get_mut(entity) {
            (thoughts.moves, thoughts.asleep) = (None, None);
        }
    }

    fn go_on(
        &mut self,
        me: &Me,
        mind: &Arc<Mind>,
        thoughts: &mut Thoughts,
        channel: Channel,
        loader: &ColumnLoader,
    ) {
        let Some(mut doing) = thoughts.doing(channel).take() else {
            return;
        };
        let Some((_, behavior)) = mind.behaviors.get(doing.index) else {
            return;
        };
        let over = self.perform(me, mind, thoughts, (&behavior.does, &mut doing), loader);
        *thoughts.doing(channel) = Some(doing);
        if over {
            self.leave(me, mind, thoughts, channel);
        }
    }

    fn allows(&self, me: &Me, mind: &Mind, thoughts: &Thoughts, behavior: &Behavior) -> bool {
        // A herd does not lie down as one.
        let late = Rng::new(me.entity.to_bits()).signed() * EARLY;
        let dusk = DUSK + late;
        behavior.when.iter().all(|condition| match *condition {
            Condition::Day => self.daylight >= dusk,
            Condition::Night => self.daylight < dusk,
            Condition::HealthBelow(share) => me.health < share,
            Condition::HealthAbove(share) => me.health > share,
            Condition::Struck => self.is_wronged(mind, thoughts),
            Condition::Young => self.rearing(me.entity).is_some_and(|r| r.is_young()),
            Condition::Hungry => self.is_hungry(me.entity),
            Condition::Tame => self.is_tame(me.entity),
            Condition::Wild => !self.is_tame(me.entity),
            Condition::Told(order) => self.is_tame(me.entity) && self.order_of(me.entity) == order,
        })
    }

    /// By the light of the sky; each creature sees dusk a little sooner or later.
    pub(in crate::game) fn is_day(&self) -> bool {
        self.daylight >= DUSK
    }

    /// Chance, the same for the same world: `salt` tells apart the draws of a tick.
    pub(in crate::game) fn chance(&self, entity: Entity, salt: u64) -> Rng {
        let turn = self.tick.wrapping_mul(0x9E37_79B9_7F4A_7C15);
        let mut rng = Rng::new(self.loot_seed ^ turn ^ entity.to_bits() ^ (salt << 56));
        Rng::new(rng.next_u64())
    }

    /// A time within `span`, in ticks.
    fn draw(&self, entity: Entity, salt: u64, span: Seconds) -> u64 {
        ticks(self.chance(entity, salt).range(span))
    }

    fn look_at(&mut self, entity: Entity, look: Option<[f32; 2]>) {
        if let Some(intent) = self.ecs.intents.get_mut(entity) {
            intent.look = look;
        }
    }

    /// World option: creatures may change blocks (grazing).
    pub fn set_creatures_change_blocks(&mut self, allowed: bool) {
        self.creatures_change_blocks = allowed;
    }

    /// World option: monsters appear and creatures attack the player first; without it, only
    /// once struck.
    pub fn set_monsters(&mut self, monsters: bool) {
        self.monsters = monsters;
    }

    /// Sets a mind aside, its creature being sent somewhere by hand, or gives it back.
    pub fn order_mob(&mut self, entity: Entity, ordered: bool) {
        self.hold_breath(entity, false);
        self.drop_load(entity);
        if let Some(thoughts) = self.ecs.thoughts.get_mut(entity) {
            *thoughts = Thoughts {
                ordered,
                ..Thoughts::default()
            };
            self.look_at(entity, None);
            self.lie(entity, None);
        }
    }
}
