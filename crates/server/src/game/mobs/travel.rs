//! Taking creatures where they are asked to go. The mind says where (`Game::mob_go`) and
//! reads how it goes (`Game::mob_travel`); here the way is asked for (`paths`), followed,
//! and asked for again when it no longer holds or when what it leads to moves. Only
//! `MoveIntent` is written.

use super::Game;
use super::detail::Detail;
use super::paths::{Ask, margin, zone};
use crate::ecs::{Aim, Entity, MoveIntent, Travel, Trip};
use crate::game::terrain::WorldTerrain;
use crate::loader::{ColumnLoader, Zone};
use glam::{DVec2, DVec3};
use strata_core::content::{MobDef, Movement};
use strata_core::coords::BlockPos;
use strata_core::path::{End, Follow, Goal, Progress, Walker};
use strata_core::physics::Body;
use strata_core::updates::BlockChange;

/// Closer than this to a place, it is there whatever was asked.
const NEAR: f64 = 0.3;
/// Near an entity, how much farther it gets before being followed again.
const SLACK: f64 = 0.7;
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
const LONGEST: u32 = 4;

/// What a trip needs to know of its creature.
struct Goer {
    entity: Entity,
    body: Body,
    walker: Walker,
    detail: Detail,
    speed: f64,
}

/// What a trip asks for this tick.
#[derive(Default)]
struct Outcome {
    intent: MoveIntent,
    ask: bool,
    door: Option<BlockPos>,
}

impl Game {
    /// Sends a creature somewhere, running or not. Asking again for the same kind of aim
    /// only moves the aim: it may be done at every thought.
    pub fn mob_go(&mut self, entity: Entity, aim: Aim, run: bool) {
        if self.ecs.mobs.get(entity).is_none() || !aim.is_sound() {
            return;
        }
        match self.ecs.trips.get_mut(entity) {
            Some(trip) if trip.aim.is_like(&aim) => (trip.aim, trip.run) = (aim, run),
            _ => self.ecs.trips.insert(entity, Trip::new(aim, run)),
        }
    }

    /// It stops where it is.
    pub fn mob_stop(&mut self, entity: Entity) {
        if self.ecs.trips.remove(entity).is_some() {
            self.steer(entity, MoveIntent::default());
        }
    }

    pub fn mob_travel(&self, entity: Entity) -> Travel {
        (self.ecs.trips.get(entity)).map_or(Travel::Idle, |trip| trip.state)
    }

    /// Where it goes and how, leaving where it looks to its mind.
    fn steer(&mut self, entity: Entity, moves: MoveIntent) {
        if let Some(intent) = self.ecs.intents.get_mut(entity) {
            let (look, rest) = (intent.look, intent.rest);
            *intent = MoveIntent {
                look,
                rest,
                ..moves
            };
        }
    }

    pub(super) fn travel_tick(&mut self, loader: &mut ColumnLoader) -> Vec<BlockChange> {
        let mut changes = Vec::new();
        for found in self.paths.collect(self.tick) {
            self.set_out(found);
        }
        let goers: Vec<Goer> = (self.ecs.trips.iter())
            .filter_map(|(entity, _)| self.goer(entity))
            .collect();
        for goer in goers {
            let Some(aim) = self.ecs.trips.get(goer.entity).map(|trip| trip.aim) else {
                continue;
            };
            let target = self.goal_of(&aim);
            let terrain = WorldTerrain::new(loader, &self.rules, self.border);
            let Some(trip) = self.ecs.trips.get_mut(goer.entity) else {
                continue;
            };
            let now = Now {
                tick: self.tick,
                terrain: &terrain,
                loader,
            };
            let outcome = match target {
                Some(goal) => trip.advance(&goer, goal, &now),
                None => trip.lose(),
            };
            if let (true, Some(goal)) = (outcome.ask, target) {
                let ask = Ask {
                    entity: goer.entity,
                    feet: goer.body.position,
                    goal,
                    walker: goer.walker,
                    limits: goer.detail.limits(),
                    away: self.away_from_player(goer.body.position),
                };
                let ticket = self.paths.ask(ask, self.tick);
                if let Some(trip) = self.ecs.trips.get_mut(goer.entity) {
                    trip.search = Some(ticket);
                    trip.sought = Some(goal);
                    trip.asked = self.tick;
                }
            }
            self.steer(goer.entity, outcome.intent);
            if let Some(door) = outcome.door {
                self.mob_opens(loader, door, goer.body.position, &mut changes);
            }
        }
        let terrain = WorldTerrain::new(loader, &self.rules, self.border);
        let around = (&terrain, self.border);
        let known = (self.paths).start(loader, self.rules.paths(), around, self.tick);
        for found in known {
            self.set_out(found);
        }
        changes
    }

    /// Those awake and close enough; the others wait where they are.
    fn goer(&self, entity: Entity) -> Option<Goer> {
        let mob = self.ecs.mobs.get(entity)?;
        let (def, body) = (self.rules.mob(mob.kind)?, *self.ecs.bodies.get(entity)?);
        let run = self.ecs.trips.get(entity)?.run;
        (mob.awake && mob.detail != Detail::Asleep).then_some(Goer {
            entity,
            body,
            walker: Walker::new(def, body.stature)?,
            detail: mob.detail,
            speed: speed(def, run),
        })
    }

    fn goal_of(&self, aim: &Aim) -> Option<Goal> {
        Some(match *aim {
            Aim::Place { at, within } => Goal::Reach { at, within },
            Aim::Entity { entity, within } => Goal::Reach {
                at: self.ecs.bodies.get(entity)?.position,
                within,
            },
            Aim::Away { from, distance } => Goal::Flee { from, distance },
        })
    }

    /// The answer to a search, if it is still wanted.
    fn set_out(&mut self, found: super::paths::Found) {
        let Some(trip) = self.ecs.trips.get_mut(found.ask.entity) else {
            return;
        };
        if trip
            .search
            .as_ref()
            .is_none_or(|search| search.id != found.id)
        {
            return;
        }
        trip.search = None;
        trip.looked = found.seen;
        match found.route {
            Some(route) => {
                let end = route.last().unwrap_or(found.ask.feet);
                let gains = found.ask.feet.distance(end) > SLACK;
                trip.follow = Some(Follow::new(route, found.ask.feet));
                if gains || trip.state != Travel::Partial {
                    trip.state = Travel::Going;
                }
            }
            None => trip.fail(Travel::Blocked, self.tick),
        }
    }
}

fn speed(def: &MobDef, run: bool) -> f64 {
    match def.movement {
        Movement::Land if run => def.run,
        Movement::Land => def.walk,
        Movement::Water => def.swim,
        Movement::Air => def.fly,
    }
}

impl Aim {
    fn is_sound(&self) -> bool {
        match *self {
            Self::Place { at, within } => at.is_finite() && within.is_finite(),
            Self::Entity { within, .. } => within.is_finite(),
            Self::Away { from, distance } => from.is_finite() && distance.is_finite(),
        }
    }

    /// The same errand, whose place alone may have moved.
    fn is_like(&self, other: &Self) -> bool {
        match (self, other) {
            (Self::Entity { entity, .. }, Self::Entity { entity: other, .. }) => entity == other,
            _ => std::mem::discriminant(self) == std::mem::discriminant(other),
        }
    }
}

struct Now<'a> {
    tick: u64,
    terrain: &'a WorldTerrain<'a>,
    loader: &'a ColumnLoader,
}

impl Trip {
    fn lose(&mut self) -> Outcome {
        self.follow = None;
        self.search = None;
        self.state = Travel::Lost;
        Outcome::default()
    }

    fn fail(&mut self, state: Travel, tick: u64) {
        self.state = state;
        let follow = self.follow.take();
        self.watched = follow.map(|follow| {
            let route = follow.route;
            zone(route.last().unwrap_or_default(), &route, margin(&route))
        });
        self.not_before = tick + (PAUSE << self.failures.min(LONGEST));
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

    fn advance(&mut self, goer: &Goer, goal: Goal, now: &Now<'_>) -> Outcome {
        let feet = goer.body.position;
        let rested = matches!(self.state, Travel::Arrived);
        if is_there(&goal, feet, goer, rested) {
            self.state = Travel::Arrived;
            (self.follow, self.search, self.failures) = (None, None, 0);
            return Outcome::default();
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
            Progress::AtDoor(door) => Outcome {
                door: Some(door),
                ..Outcome::default()
            },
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
                self.fail(Travel::Partial, now.tick);
                return Outcome::default();
            }
            Progress::Stuck | Progress::Astray => {
                self.failures += 1;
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
