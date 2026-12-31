//! How a trip goes on each tick: along its way, or waiting for one.

use super::detail::Detail;
use super::paths::{margin, zone};
use crate::ecs::{Aim, Entity, MoveIntent, Travel, Trip};
use crate::game::terrain::WorldTerrain;
use crate::loader::{ColumnLoader, Zone};
use glam::{DVec2, DVec3};
use strata_core::coords::BlockPos;
use strata_core::path::{End, Goal, Progress, Walker};
use strata_core::physics::Body;

/// Closer than this to a place, it is there whatever was asked.
const NEAR: f64 = 0.3;
/// Near an entity, how much farther it gets before being followed again.
pub(super) const SLACK: f64 = 0.7;
/// The same, as a share of how near it goes: who comes to strike stays within reach.
const LOOSE: f64 = 0.3;
/// What it goes to moved: a new search past this share of the distance, within bounds.
const MOVED: f64 = 0.2;
const MOVED_BOUNDS: (f64, f64) = (1.0, 6.0);
/// Blocks left on a way cut short when the next one is asked for.
const GO_ON: f64 = 4.0;
/// Searches in a row that did not help before it gives up for a while, and ticks before
/// it tries again: longer and longer.
const TRIES: u32 = 3;
const PAUSE: u64 = 60;
/// And at least, when what it goes to or the blocks around moved.
const SHORT_PAUSE: u64 = 20;
const LONGEST: u64 = 960;
/// Shorter after someone, who may come within reach at any time.
const LONGEST_AFTER: u64 = 120;
/// Blocks from its last failure at which it is over.
const GETS_ON: f64 = 4.0;

/// What a trip needs to know of its creature.
pub(super) struct Goer {
    pub entity: Entity,
    pub body: Body,
    pub walker: Walker,
    pub detail: Detail,
    pub speed: f64,
    /// Ticks it takes to break down a door, if it does instead of opening them.
    pub batters: Option<u32>,
}

/// What a trip asks for this tick.
#[derive(Default)]
pub(super) struct Outcome {
    pub intent: MoveIntent,
    pub ask: bool,
    pub door: Option<BlockPos>,
}

pub(super) struct Now<'a> {
    pub tick: u64,
    pub terrain: &'a WorldTerrain<'a>,
    pub loader: &'a ColumnLoader,
}

impl Trip {
    pub(super) fn lose(&mut self) -> Outcome {
        self.follow = None;
        self.search = None;
        self.state = Travel::Lost;
        Outcome::default()
    }

    pub(super) fn fail(&mut self, state: Travel, tick: u64) {
        let longest = match self.aim {
            Aim::Entity { .. } => LONGEST_AFTER,
            _ => LONGEST,
        };
        self.state = state;
        let follow = self.follow.take();
        self.watched = follow.map(|follow| {
            let route = follow.route;
            zone(route.last().unwrap_or_default(), &route, margin(&route))
        });
        self.not_before = tick + (PAUSE << self.failures.min(4)).min(longest);
        self.failures = self.failures.saturating_add(1);
    }

    /// Whether what it goes to is no longer where the way leads.
    fn is_outdated(&self, goal: &Goal, feet: DVec3) -> bool {
        self.sought.is_none_or(|sought| {
            let moved = sought.center().distance(goal.center());
            let far = goal.center().distance(feet) * MOVED;
            moved > far.clamp(MOVED_BOUNDS.0, MOVED_BOUNDS.1)
        })
    }

    pub(super) fn advance(&mut self, goer: &Goer, goal: Goal, now: &Now<'_>) -> Outcome {
        let feet = goer.body.position;
        let rested = matches!(self.state, Travel::Arrived);
        if is_there(&goal, feet, goer, rested) {
            self.state = Travel::Arrived;
            (self.follow, self.search, self.failures) = (None, None, 0);
            return Outcome::default();
        }
        if self.failures > 0 && feet.distance(self.failed_at) > GETS_ON {
            self.failures = 0;
        }
        let moved = self.is_outdated(&goal, feet);
        if self.follow.is_none() {
            return self.wait(moved, now);
        }
        let mut again = moved && now.tick >= self.not_before;
        if !self.still_holds(goer, now) {
            self.follow = None;
            self.state = Travel::Searching;
            return self.search_again(now, goer);
        }
        let Some(follow) = self.follow.as_mut() else {
            return Outcome::default();
        };
        let progress = follow.step(&goer.body, &goer.walker, goer.speed, now.terrain);
        let goes_on = follow.route.goes_on(&goal, feet);
        again |= goes_on && follow.left(feet) < GO_ON;
        let end = follow.route.end;
        let mut outcome = match progress {
            Progress::Going(stride) => Outcome {
                intent: MoveIntent {
                    heading: stride.heading,
                    run: self.run && !stride.careful,
                    rise: stride.rise,
                    jump: stride.jump,
                    ..MoveIntent::default()
                },
                ..Outcome::default()
            },
            Progress::AtDoor(door) => {
                if goer.batters.is_some() {
                    follow.keep_busy();
                }
                Outcome {
                    door: Some(door),
                    ..Outcome::default()
                }
            }
            Progress::Done if moved || goes_on => {
                self.follow = None;
                self.state = Travel::Searching;
                return self.search_again(now, goer);
            }
            Progress::Done if end == End::Reached => {
                (self.follow, self.failures) = (None, 0);
                self.state = Travel::Arrived;
                return Outcome::default();
            }
            Progress::Done => {
                // The ground around the way is watched: it may open.
                self.failed_at = feet;
                self.fail(Travel::Partial, now.tick);
                return Outcome::default();
            }
            Progress::Stuck | Progress::Astray => {
                self.failures += 1;
                self.failed_at = feet;
                if self.failures > TRIES {
                    self.fail(Travel::Blocked, now.tick);
                    return Outcome::default();
                }
                self.follow = None;
                self.state = Travel::Searching;
                return self.search_again(now, goer);
            }
        };
        if again && self.search.is_none() {
            self.not_before = now.tick + goer.detail.patience();
            outcome.ask = true;
        }
        outcome
    }

    /// Without a way: it waits for one, or for the time to try again.
    fn wait(&mut self, moved: bool, now: &Now<'_>) -> Outcome {
        let searching = self.search.is_some();
        let gave_up = matches!(self.state, Travel::Partial | Travel::Blocked);
        let changes = &now.loader.changes;
        let opened = |zone: &Zone| changes.touched(self.looked, zone);
        let stirred = moved || self.watched.as_ref().is_some_and(opened);
        let pause = if gave_up { SHORT_PAUSE } else { 0 };
        let due = now.tick >= self.not_before || (stirred && now.tick >= self.asked + pause);
        if !searching && !gave_up {
            self.state = Travel::Searching;
        }
        Outcome {
            ask: !searching && due,
            ..Outcome::default()
        }
    }

    fn search_again(&mut self, now: &Now<'_>, goer: &Goer) -> Outcome {
        self.not_before = now.tick + goer.detail.patience();
        Outcome {
            ask: self.search.is_none(),
            ..Outcome::default()
        }
    }

    /// Looks at the way again when a block changed around it.
    fn still_holds(&mut self, goer: &Goer, now: &Now<'_>) -> bool {
        let Some(follow) = &self.follow else {
            return true;
        };
        let (changes, since) = (&now.loader.changes, self.looked);
        self.looked = changes.count();
        if since == self.looked {
            return true;
        }
        let zone = zone(goer.body.position, &follow.route, margin(&follow.route));
        !changes.touched(since, &zone) || follow.holds(now.terrain, &goer.walker)
    }
}

/// Close enough to its aim to stop; once `rested`, it takes a little more to leave.
fn is_there(goal: &Goal, feet: DVec3, goer: &Goer, rested: bool) -> bool {
    let slack = if rested { SLACK } else { 0.0 };
    match *goal {
        Goal::Reach { at, within } => {
            let slack = slack.min(within * LOOSE);
            let offset = feet - at;
            let flat = DVec2::new(offset.x, offset.z).length();
            let (away, level) = match goer.walker.is_free() {
                true => (offset.length(), true),
                false => (flat, offset.y.abs() <= 1.5),
            };
            level && away <= within.max(NEAR) + slack
        }
        Goal::Flee { from, distance } => {
            let offset = feet - from;
            DVec2::new(offset.x, offset.z).length() >= distance - slack
        }
    }
}
