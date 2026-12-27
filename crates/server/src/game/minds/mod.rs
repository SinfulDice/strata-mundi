//! What creatures decide. Those whose turn it is (`Game::thinkers`) perceive what is around
//! them (`perceive`), weigh the behaviours of their mind (`strata_core::mind`), then go on
//! with the best one of each channel: a way to move (`calm`, `flight`, `chase`) and a blow
//! or a shot (`fight`). Nothing here knows any species.
//!
//! A new brick: a variant of `Brick` with what is wrong in it, its `urgency` here, and what
//! it does in `perform`.

mod calm;
mod chase;
mod fight;
mod flight;
mod light;
mod noises;
mod perceive;
mod whom;

pub(in crate::game) use fight::Blow;
pub use light::Glimpses;
pub use noises::Noises;
pub(in crate::game) use perceive::{MobGrid, within};

use super::Game;
use crate::clock::TICKS_PER_SECOND;
use crate::ecs::{Doing, Entity, MoveIntent, Peril, Thoughts};
use crate::loader::ColumnLoader;
use glam::DVec3;
use perceive::Rays;
use std::sync::Arc;
use strata_core::coords::{BlockPos, SECTION_SIZE};
use strata_core::mind::{Behavior, Brick, Channel, Condition, Going, Mind, Seconds, Who, choose};
use strata_core::physics::Body;
use strata_core::rng::Rng;

/// Ticks during which a behaviour that has just begun is hardly given up.
const FRESH: u64 = 20;
/// Seconds of peace once the world around the player is there.
const PEACE: f32 = 3.0;
/// Daylight between night and day.
const DUSK: f32 = 0.5;

/// The creature thinking, as it is now.
struct Me {
    entity: Entity,
    body: Body,
    /// Where it looks: yaw and pitch.
    look: [f32; 2],
    /// Share of its health left.
    health: f32,
    peril: Option<Peril>,
}

impl Me {
    fn away_from(&self, place: DVec3) -> f64 {
        self.body.position.distance(place)
    }
}

fn ticks(seconds: f32) -> u64 {
    (seconds * TICKS_PER_SECOND as f32).round() as u64
}

impl Game {
    pub(super) fn minds_tick(&mut self, loader: &ColumnLoader) {
        self.watch_arrival(loader);
        if !self.thinking {
            return;
        }
        let mut thinkers = self.thinkers();
        // Who had no turn to look comes first.
        thinkers.sort_unstable();
        let turn = usize::from(!self.tick.is_multiple_of(2));
        let first = (self.unseeing[turn].take())
            .and_then(|entity| thinkers.iter().position(|&thinker| thinker >= entity));
        thinkers.rotate_left(first.unwrap_or(0));
        let mut rays = Rays::default();
        for entity in thinkers {
            self.think(entity, loader, &mut rays);
        }
        self.unseeing[turn] = rays.refused;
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
        let (Some(mind), Some(me)) = (species.and_then(|s| s.mind.clone()), self.me(entity)) else {
            return;
        };
        let Some(thoughts) = self.ecs.thoughts.get_mut(entity) else {
            return;
        };
        if thoughts.ordered {
            return;
        }
        let mut thoughts = std::mem::take(thoughts);
        thoughts.paused.resize(mind.behaviors.len(), 0);
        self.perceive(&me, &mind, &mut thoughts, (loader, rays));
        for channel in Channel::ALL {
            self.decide(&me, &mind, &mut thoughts, channel);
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
        })
    }

    fn decide(&mut self, me: &Me, mind: &Arc<Mind>, thoughts: &mut Thoughts, channel: Channel) {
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
                    && self.allows(me, behavior)
                    && self.makes_sense(me, mind, thoughts, (&behavior.does, goes_on));
                (index, if makes_sense { behavior.weight } else { 0.0 })
            })
            .collect();
        let chosen = choose(scores, going);
        if chosen != going.map(|going| going.index) {
            self.leave(me, mind, thoughts, channel);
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
            self.mob_stop(me.entity);
            self.steer(me.entity, MoveIntent::default());
            self.look_at(me.entity, None);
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

    fn allows(&self, me: &Me, behavior: &Behavior) -> bool {
        behavior.when.iter().all(|condition| match *condition {
            Condition::Day => self.daylight >= DUSK,
            Condition::Night => self.daylight < DUSK,
            Condition::HealthBelow(share) => me.health < share,
            Condition::HealthAbove(share) => me.health > share,
        })
    }

    /// Whether a brick has something to do now. Those going on are held a little longer
    /// (`goes_on`), so that a limit is not crossed back and forth.
    fn makes_sense(
        &self,
        me: &Me,
        mind: &Mind,
        thoughts: &Thoughts,
        (brick, goes_on): (&Brick, bool),
    ) -> bool {
        let nearest = |whom: &[Who]| self.nearest(me, mind, thoughts, whom);
        let swings =
            || goes_on && (thoughts.acts.as_ref()).is_some_and(|doing| doing.plan.swing.is_some());
        match brick {
            Brick::Rest { .. } | Brick::Wander { .. } => true,
            Brick::Follow {
                whom, near, far, ..
            } => {
                let limit = if goes_on { *near } else { *far };
                nearest(whom).is_some_and(|known| me.away_from(known.at) > limit)
            }
            Brick::Flee { whom, distance, .. } => {
                let limit = distance * if goes_on { 1.0 } else { 0.6 };
                nearest(whom).is_some_and(|known| me.away_from(known.at) < limit)
            }
            Brick::Escape => me.peril.is_some(),
            Brick::Hunt { whom, .. } => self.quarry(me, mind, thoughts, whom).is_some(),
            Brick::KeepAway { whom, most, .. } => {
                let quarry = self.quarry(me, mind, thoughts, whom);
                quarry.is_some_and(|known| known.visible && me.away_from(known.at) < *most)
            }
            Brick::Strike(strike) => {
                swings()
                    || (self.quarry(me, mind, thoughts, &strike.whom))
                        .is_some_and(|known| self.can_hit(me, known, strike.reach))
            }
            Brick::Shoot(shot) => {
                swings()
                    || (self.quarry(me, mind, thoughts, &shot.whom)).is_some_and(|known| {
                        let away = me.away_from(known.at);
                        known.visible && (shot.range.0..=shot.range.1).contains(&away)
                    })
            }
        }
    }

    /// One thought of a behaviour; whether it is over.
    fn perform(
        &mut self,
        me: &Me,
        mind: &Mind,
        thoughts: &mut Thoughts,
        (brick, doing): (&Brick, &mut Doing),
        loader: &ColumnLoader,
    ) -> bool {
        let plan = &mut doing.plan;
        match brick {
            Brick::Rest {
                lasts,
                watches,
                within,
            } => {
                let watched = self.nearest(me, mind, thoughts, watches);
                let watched =
                    watched.filter(|known| known.visible && me.away_from(known.at) <= *within);
                self.rest(me, plan, *lasts, watched.copied())
            }
            Brick::Wander { range, home, run } => {
                let home = (thoughts.home)
                    .filter(|place| me.away_from(*place) <= home * 2.0)
                    .map_or((me.body.position, *home), |place| (place, *home));
                thoughts.home = Some(home.0);
                self.wander(me, plan, (*range, home, *run), loader)
            }
            Brick::Follow {
                whom, near, run, ..
            } => {
                let known = self.nearest(me, mind, thoughts, whom).copied();
                self.follow(me, known, (*near, *run))
            }
            Brick::Flee {
                whom,
                distance,
                run,
            } => {
                let known = self.nearest(me, mind, thoughts, whom).copied();
                self.flee(me, known, (*distance, *run))
            }
            Brick::Escape => self.escape(me, plan, loader),
            Brick::Hunt {
                whom,
                near,
                run,
                search,
            } => {
                let quarry = self.quarry(me, mind, thoughts, whom).copied();
                let over = self.hunt(me, plan, quarry, (*near, *run, *search));
                if let (true, Some(quarry)) = (over, quarry) {
                    thoughts.known.retain(|known| known.entity != quarry.entity);
                }
                over
            }
            Brick::KeepAway {
                whom,
                least,
                most,
                run,
            } => {
                let quarry = self.quarry(me, mind, thoughts, whom).copied();
                self.keep_away(me, plan, quarry, (*least, *most, *run))
            }
            Brick::Strike(strike) => {
                let quarry = self.quarry(me, mind, thoughts, &strike.whom).copied();
                self.strike_with(me, (thoughts, plan), quarry, strike, loader);
                false
            }
            Brick::Shoot(shot) => {
                let quarry = self.quarry(me, mind, thoughts, &shot.whom).copied();
                self.shoot_with(me, (thoughts, plan), quarry, shot);
                false
            }
        }
    }

    /// Chance, the same for the same world: `salt` tells apart the draws of a tick.
    fn chance(&self, entity: Entity, salt: u64) -> Rng {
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

    /// World option: creatures attack the player first; without it, only once struck.
    pub fn set_monsters(&mut self, monsters: bool) {
        self.monsters = monsters;
    }

    /// Sets a mind aside, its creature being sent somewhere by hand, or gives it back.
    pub fn order_mob(&mut self, entity: Entity, ordered: bool) {
        if let Some(thoughts) = self.ecs.thoughts.get_mut(entity) {
            *thoughts = Thoughts {
                ordered,
                ..Thoughts::default()
            };
            self.look_at(entity, None);
        }
    }
}
