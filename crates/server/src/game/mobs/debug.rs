//! The ways of creatures, told to a client that shows them (debugging).

use super::Game;
use crate::ecs::{Entity, Travel, Trip};
use std::collections::HashMap;
use strata_core::path::End;
use strata_protocol::{PathView, ServerMessage, TravelView};

impl Game {
    pub fn show_paths(&mut self, shown: bool) {
        self.path_views = shown.then(HashMap::new);
    }

    /// Where a creature goes, through what, and how it gets on.
    pub fn path_view(&self, entity: Entity) -> Option<PathView> {
        let trip = self.ecs.trips.get(entity)?;
        Some(view(trip, self.mob_travel(entity)))
    }

    pub(super) fn report_paths(&mut self) {
        let Some(mut known) = self.path_views.take() else {
            return;
        };
        let shown = |entity: Entity| {
            let mob = self.ecs.mobs.get(entity)?;
            mob.shown.and(self.path_view(entity))
        };
        let gone: Vec<Entity> = (known.keys().copied())
            .filter(|&entity| shown(entity).is_none())
            .collect();
        let mut news: Vec<(Entity, Option<PathView>)> = Vec::new();
        for entity in gone {
            known.remove(&entity);
            news.push((entity, None));
        }
        for (entity, _) in self.ecs.trips.iter() {
            if let Some(view) = shown(entity).filter(|view| known.get(&entity) != Some(view)) {
                known.insert(entity, view.clone());
                news.push((entity, Some(view)));
            }
        }
        let tell = |(entity, path): (Entity, _)| ServerMessage::CreaturePath {
            id: entity.net(),
            path,
        };
        self.messages.extend(news.into_iter().map(tell));
        self.path_views = Some(known);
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
