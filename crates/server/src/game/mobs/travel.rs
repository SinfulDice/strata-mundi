//! Taking creatures where they are asked to go. The mind says where (`Game::mob_go`) and
//! reads how it goes (`Game::mob_travel`); here the way is asked for (`paths`), followed,
//! and asked for again when it no longer holds or when what it leads to moves. Only
//! `MoveIntent` is written.

use super::Game;
use super::detail::Detail;
use super::paths::Ask;
use super::trip::{Goer, Now, SLACK};
use crate::ecs::{Aim, Entity, MoveIntent, Travel, Trip};
use crate::game::terrain::WorldTerrain;
use crate::loader::ColumnLoader;
use glam::DVec3;
use strata_core::companion_gear::CreatureStat;
use strata_core::content::{MobDef, Movement};
use strata_core::mind::Noise;
use strata_core::path::{Follow, Goal, Walker};
use strata_core::updates::BlockChange;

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
    pub(in crate::game) fn steer(&mut self, entity: Entity, moves: MoveIntent) {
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
        self.mend_doors();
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
            let target = self.goal_of(&aim, goer.walker.is_flyer());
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
            if let (Some(door), Some(ticks)) = (outcome.door, goer.batters) {
                self.batter(loader, (goer.entity, ticks), door, &mut changes);
            } else if outcome.door.is_some() && !goer.walker.goes_through_doors() {
                // It was let through as long as it could break the door down.
                if let Some(trip) = self.ecs.trips.get_mut(goer.entity) {
                    trip.fail(Travel::Blocked, self.tick);
                }
            } else if let Some(door) = outcome.door {
                self.mob_opens(loader, door, goer.body.position, &mut changes);
                let at = goer.body.position;
                self.make_noise(Noise::Door, at, goer.entity);
            }
        }
        let terrain = WorldTerrain::new(loader, &self.rules, self.border);
        let around = (&terrain, self.border);
        let bodies = &self.ecs.bodies;
        let feet = |entity| bodies.get(entity).map(|body| body.position);
        self.paths.freshen(feet);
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
        let batters = self.batters(entity);
        let walker = Walker::new(def, body.stature)?;
        (mob.awake && mob.detail != Detail::Asleep).then_some(Goer {
            entity,
            body,
            walker: batters.map_or(walker, |(_, cost)| walker.through_doors(cost)),
            batters: batters.map(|(ticks, _)| ticks),
            detail: mob.detail,
            speed: speed(def, run) * f64::from(mob.tack.bonus.on(CreatureStat::Speed, 1.0)),
        })
    }

    /// Flyers come to the chest of who they go to, not to their feet.
    fn goal_of(&self, aim: &Aim, flies: bool) -> Option<Goal> {
        Some(match *aim {
            Aim::Place { at, within } => Goal::Reach { at, within },
            Aim::Entity { entity, within } => {
                let body = self.ecs.bodies.get(entity)?;
                let lift = if flies {
                    body.stature.height / 2.0
                } else {
                    0.0
                };
                Goal::Reach {
                    at: body.position + DVec3::Y * lift,
                    within,
                }
            }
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
        let Some(feet) = self.ecs.bodies.get(found.ask.entity).map(|b| b.position) else {
            return;
        };
        let Some(route) = found.route else {
            // The way it is on, if any, is checked as it goes.
            if trip.follow.is_none() {
                trip.failed_at = feet;
                trip.fail(Travel::Blocked, self.tick);
            }
            return;
        };
        let end = route.last().unwrap_or(feet);
        let Some(follow) = Follow::joining(route, found.ask.feet, feet) else {
            // Too far off by now: from here, then.
            trip.sought = None;
            trip.not_before = self.tick;
            return;
        };
        trip.looked = found.seen;
        trip.follow = Some(follow);
        if feet.distance(end) > SLACK || trip.state != Travel::Partial {
            trip.state = Travel::Going;
        }
    }
}

fn speed(def: &MobDef, run: bool) -> f64 {
    match def.movement {
        Movement::Land if run => def.run,
        Movement::Land => def.walk,
        Movement::Water => def.swim,
        Movement::Air if run => def.dive.unwrap_or(def.fly),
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
