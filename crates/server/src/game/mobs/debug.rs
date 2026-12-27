//! The ways and the minds of the creatures nearby, told to a client that shows them
//! (debugging), to who may cheat only.

use super::Game;
use crate::ecs::{Entity, Travel, Trip};
use std::collections::HashMap;
use strata_core::mind::{Channel, Noise};
use strata_core::path::End;
use strata_protocol::commands::Feedback;
use strata_protocol::{MindView, PathView, ServerMessage, TravelView};

/// Farthest a creature is watched, in blocks, how many of them, and ticks between two looks.
const RANGE: f64 = 48.0;
const MOST: usize = 32;
const EVERY: u64 = 4;

/// What the client knows of those it watches.
#[derive(Default)]
pub struct Watch {
    paths: HashMap<Entity, PathView>,
    minds: HashMap<Entity, MindView>,
}

/// What changed since `known`, which becomes what is `now`.
fn news<V: PartialEq + Clone>(
    known: &mut HashMap<Entity, V>,
    now: Vec<(Entity, V)>,
) -> Vec<(Entity, Option<V>)> {
    let still = |entity: &Entity| now.iter().any(|(other, _)| other == entity);
    let mut gone: Vec<Entity> = known.keys().copied().filter(|e| !still(e)).collect();
    gone.sort_unstable();
    let mut news: Vec<_> = gone.into_iter().map(|entity| (entity, None)).collect();
    for (entity, _) in &news {
        known.remove(entity);
    }
    for (entity, view) in now {
        if known.get(&entity) != Some(&view) {
            known.insert(entity, view.clone());
            news.push((entity, Some(view)));
        }
    }
    news
}

impl Game {
    /// Refused to who may not cheat.
    pub fn watch_creatures(&mut self, watched: bool) {
        let allowed = watched && self.may_watch();
        if watched && !allowed {
            let refusal = Feedback::error("debug-creatures-refused", &[]);
            self.messages.push(ServerMessage::Notice(refusal));
        }
        self.watch = allowed.then(Watch::default);
        self.messages
            .push(ServerMessage::WatchingCreatures(allowed));
    }

    fn may_watch(&self) -> bool {
        self.commands_allowed || self.is_creative()
    }

    /// World option: cheating commands may be used.
    pub fn set_commands_allowed(&mut self, allowed: bool) {
        self.commands_allowed = allowed;
    }

    /// Where a creature goes, through what, and how it gets on.
    pub fn path_view(&self, entity: Entity) -> Option<PathView> {
        let trip = self.ecs.trips.get(entity)?;
        Some(view(trip, self.mob_travel(entity)))
    }

    fn mind_view(&self, entity: Entity) -> Option<MindView> {
        let mob = self.ecs.mobs.get(entity)?;
        let (body, health) = (self.ecs.bodies.get(entity)?, self.ecs.healths.get(entity)?);
        let thoughts = self.ecs.thoughts.get(entity)?;
        let mind = self.rules.entity(mob.kind)?.mind.as_ref();
        let doing = |channel: Channel| match channel {
            Channel::Moves => thoughts.moves.as_ref(),
            Channel::Acts => thoughts.acts.as_ref(),
        };
        let name = |channel: Channel| {
            let (name, _) = mind?.behaviors.get(doing(channel)?.index)?;
            Some(name.clone())
        };
        let whom = Channel::ALL.into_iter().find_map(|c| doing(c)?.plan.whom);
        let senses = (mind.map(|mind| mind.senses.dulled(thoughts.asleep))).unwrap_or_default();
        let look = self.ecs.intents.get(entity).and_then(|intent| intent.look);
        let steps = self.rules.perception.loudness(Noise::Step);
        Some(MindView {
            moves: name(Channel::Moves),
            acts: name(Channel::Acts),
            target: (whom.and_then(|whom| thoughts.of(whom))).map(|known| known.at.to_array()),
            health: [health.current, health.max],
            eyes: body.eyes().to_array(),
            look: look.unwrap_or([mob.yaw, 0.0]),
            sight: senses.sight as f32,
            cone: senses.cone as f32,
            hearing: (senses.hearing * steps) as f32,
        })
    }

    /// Those shown to the client, the nearest first.
    fn watched(&self) -> Vec<Entity> {
        let mut near: Vec<(f64, Entity)> = (self.ecs.mobs.iter())
            .filter(|(_, mob)| mob.shown.is_some())
            .filter_map(|(entity, _)| {
                let at = self.ecs.bodies.get(entity)?.position;
                Some((self.away_from_player(at), entity))
            })
            .filter(|(away, _)| *away <= RANGE)
            .collect();
        near.sort_by(|a, b| a.0.total_cmp(&b.0).then(a.1.cmp(&b.1)));
        near.truncate(MOST);
        near.into_iter().map(|(_, entity)| entity).collect()
    }

    pub(super) fn report_watched(&mut self) {
        if self.watch.is_none() {
            return;
        }
        if !self.may_watch() {
            return self.watch_creatures(false);
        }
        if !self.tick.is_multiple_of(EVERY) {
            return;
        }
        let watched = self.watched();
        let paths = (watched.iter().copied())
            .filter_map(|entity| Some((entity, self.path_view(entity)?)))
            .collect();
        let minds = (watched.iter().copied())
            .filter_map(|entity| Some((entity, self.mind_view(entity)?)))
            .collect();
        let Some(watch) = &mut self.watch else {
            return;
        };
        for (entity, path) in news(&mut watch.paths, paths) {
            let id = entity.net();
            self.messages.push(ServerMessage::CreaturePath { id, path });
        }
        for (entity, mind) in news(&mut watch.minds, minds) {
            let (id, mind) = (entity.net(), mind.map(Box::new));
            self.messages.push(ServerMessage::CreatureMind { id, mind });
        }
    }
}

fn view(trip: &Trip, state: Travel) -> PathView {
    let points = trip
        .follow
        .as_ref()
        .map_or(&[][..], |follow| follow.ahead());
    let end = trip.follow.as_ref().map(|follow| follow.route.end);
    PathView {
        state: state.into(),
        goal: trip.sought.map(|goal| goal.center().to_array()),
        points: points.iter().map(|point| point.at.to_array()).collect(),
        complete: end == Some(End::Reached),
    }
}

impl From<Travel> for TravelView {
    fn from(state: Travel) -> Self {
        match state {
            Travel::Idle => Self::Idle,
            Travel::Searching => Self::Searching,
            Travel::Going => Self::Going,
            Travel::Arrived => Self::Arrived,
            Travel::Partial => Self::Partial,
            Travel::Blocked => Self::Blocked,
            Travel::Lost => Self::Lost,
        }
    }
}
