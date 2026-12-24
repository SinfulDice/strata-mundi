//! The searches of ways: a few at a time, on the generation threads, the creatures nearest
//! to the player first. The tick never waits for them. Ways lately found serve again.

use crate::ecs::{Entity, Ticket};
use crate::game::terrain::WorldTerrain;
use crate::loader::{ColumnLoader, Zone};
use crossbeam_channel::{Receiver, Sender, unbounded};
use glam::DVec3;
use std::collections::VecDeque;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use strata_core::coords::BlockPos;
use strata_core::path::{End, Goal, Limits, PathBlocks, Region, Route, Walker, Waypoint, find};

/// Searches started in a tick, and going on at once.
const PER_TICK: usize = 8;
const AT_ONCE: usize = 8;
/// Ways kept, and for how many ticks.
const KEPT: usize = 32;
const KEPT_FOR: u64 = 200;
/// Another creature joins a known way if that makes it walk this many blocks more at most.
const DETOUR: f64 = 2.0;
/// Points of a known way it may join, looked at from the last one.
const JOINED: usize = 3;
/// Blocks around a way whose change may show a better one.
const MARGIN: i32 = 2;
const WIDE_MARGIN: i32 = 12;
/// Ticks of waiting worth one block of distance to the player.
const FAIRNESS: f64 = 1.0;

/// A creature asking for its way.
#[derive(Debug, Clone, Copy)]
pub struct Ask {
    pub entity: Entity,
    pub feet: DVec3,
    pub goal: Goal,
    pub walker: Walker,
    pub limits: Limits,
    /// Blocks from the player: the nearest go first.
    pub away: f64,
}

struct Waiting {
    ask: Ask,
    id: u64,
    since: u64,
    cancelled: Arc<AtomicBool>,
}

pub struct Found {
    pub ask: Ask,
    pub id: u64,
    /// `None` when there is nowhere to go from there.
    pub route: Option<Route>,
    /// The change of the world it was found at.
    pub seen: u64,
}

/// A way found lately.
struct Known {
    ask: Ask,
    route: Route,
    zone: Zone,
    seen: u64,
    found: u64,
}

pub struct Paths {
    waiting: Vec<Waiting>,
    out: usize,
    results: (Sender<Found>, Receiver<Found>),
    known: VecDeque<Known>,
    ids: u64,
    /// Searches run within the tick: always the same outcome, for tests.
    pub inline: bool,
}

impl Default for Paths {
    fn default() -> Self {
        Self {
            waiting: Vec::new(),
            out: 0,
            results: unbounded(),
            known: VecDeque::new(),
            ids: 0,
            inline: false,
        }
    }
}

/// Where a change may open a better way: anywhere near, for one that does not get there.
pub fn margin(route: &Route) -> i32 {
    match route.end {
        End::Reached => MARGIN,
        End::Nearest | End::Cut => WIDE_MARGIN,
    }
}

/// The blocks around a route.
pub fn zone(feet: DVec3, route: &Route, margin: i32) -> Zone {
    let points = route.points.iter().map(|point| point.at);
    let (min, max) = points.fold((feet, feet), |(min, max), at| (min.min(at), max.max(at)));
    let (min, max) = (min.floor().as_ivec3(), max.floor().as_ivec3());
    Zone {
        min: BlockPos::new(min.x - margin, min.y - margin, min.z - margin),
        max: BlockPos::new(max.x + margin, max.y + margin, max.z + margin),
    }
}

impl Paths {
    pub fn ask(&mut self, ask: Ask, tick: u64) -> Ticket {
        self.ids += 1;
        let cancelled = Arc::new(AtomicBool::new(false));
        self.waiting.push(Waiting {
            ask,
            id: self.ids,
            since: tick,
            cancelled: Arc::clone(&cancelled),
        });
        Ticket {
            id: self.ids,
            cancelled,
        }
    }

    /// The searches done since the last call; those nobody wants any more are left out.
    pub fn collect(&mut self, tick: u64) -> Vec<Found> {
        let mut all = Vec::new();
        while let Ok(found) = self.results.1.try_recv() {
            self.out = self.out.saturating_sub(1);
            if let Some(route) = &found.route {
                self.remember(&found, route.clone(), tick);
            }
            all.push(found);
        }
        // Whatever the thread that was first.
        all.sort_by_key(|found| found.id);
        all
    }

    fn remember(&mut self, found: &Found, route: Route, tick: u64) {
        if self.known.len() == KEPT {
            self.known.pop_front();
        }
        self.known.push_back(Known {
            ask: found.ask,
            zone: zone(found.ask.feet, &route, margin(&route)),
            route,
            seen: found.seen,
            found: tick,
        });
    }

    /// The searches waiting start from where the creatures are by now.
    pub fn freshen(&mut self, feet: impl Fn(Entity) -> Option<DVec3>) {
        for ask in self.waiting.iter_mut().map(|waiting| &mut waiting.ask) {
            ask.feet = feet(ask.entity).unwrap_or(ask.feet);
        }
    }

    /// Starts the searches waiting, or answers at once those a known way will do for.
    pub fn start(
        &mut self,
        loader: &ColumnLoader,
        blocks: &Arc<PathBlocks>,
        (terrain, border): (&WorldTerrain<'_>, i32),
        tick: u64,
    ) -> Vec<Found> {
        self.waiting
            .retain(|waiting| !waiting.cancelled.load(Ordering::Relaxed));
        if self.waiting.is_empty() {
            return Vec::new();
        }
        let turn = |waiting: &Waiting| {
            waiting.ask.away - tick.saturating_sub(waiting.since) as f64 / FAIRNESS
        };
        self.waiting
            .sort_by(|a, b| turn(a).total_cmp(&turn(b)).then(a.id.cmp(&b.id)));
        let changes = &loader.changes;
        self.known.retain(|known| {
            tick.saturating_sub(known.found) < KEPT_FOR && !changes.touched(known.seen, &known.zone)
        });
        let mut answers = Vec::new();
        for waiting in self
            .waiting
            .drain(..self.waiting.len().min(PER_TICK))
            .collect::<Vec<_>>()
        {
            if let Some(route) = self.join(&waiting.ask, terrain) {
                answers.push(Found {
                    ask: waiting.ask,
                    id: waiting.id,
                    route: Some(route),
                    seen: changes.count(),
                });
                continue;
            }
            if self.out >= AT_ONCE || !self.send(&waiting, loader, blocks, border) {
                self.waiting.push(waiting);
                continue;
            }
            self.out += 1;
        }
        answers
    }

    fn send(
        &self,
        waiting: &Waiting,
        loader: &ColumnLoader,
        blocks: &Arc<PathBlocks>,
        border: i32,
    ) -> bool {
        let (ask, id) = (waiting.ask, waiting.id);
        let reach = ask.limits.distance + ask.walker.width + 1.0;
        let rules = (Arc::clone(blocks), border);
        let region = Region::around(ask.feet, reach, rules, |pos| loader.shared_column(pos));
        let cancelled = Arc::clone(&waiting.cancelled);
        let (results, seen) = (self.results.0.clone(), loader.changes.count());
        let search = move || {
            let stop = || cancelled.load(Ordering::Relaxed);
            let route = (!stop())
                .then(|| find(&region, &ask.walker, ask.feet, &ask.goal, &ask.limits, stop))
                .flatten();
            // Nobody listens once the world is closed.
            let _ = results.send(Found {
                ask,
                id,
                route,
                seen,
            });
        };
        if self.inline {
            search();
            return true;
        }
        loader.run_aside(Box::new(search))
    }

    /// The end of a way known to the same goal, if it goes straight to one of its points.
    fn join(&self, ask: &Ask, terrain: &WorldTerrain<'_>) -> Option<Route> {
        self.known.iter().rev().find_map(|known| {
            let same = known.ask.walker == ask.walker
                && known.ask.goal == ask.goal
                && known.ask.limits == ask.limits
                && known.route.end != End::Cut;
            let near = ask.feet.distance(known.ask.feet);
            if !same || near > ask.limits.distance / 4.0 {
                return None;
            }
            let count = known.route.points.len();
            let best = length(known.ask.feet, &known.route.points) - near;
            (0..count).rev().take(JOINED).find_map(|first| {
                let points = known.route.points.get(first..)?;
                if length(ask.feet, points) > best + DETOUR {
                    return None;
                }
                let route = Route {
                    points: points.to_vec(),
                    ..known.route
                };
                (route.welcomes(terrain, &ask.walker, ask.feet)).then_some(route)
            })
        })
    }

    #[cfg(test)]
    pub fn loads(&self) -> (usize, usize, usize) {
        (self.waiting.len(), self.out, self.known.len())
    }
}

fn length(feet: DVec3, points: &[Waypoint]) -> f64 {
    let mut at = feet;
    (points.iter())
        .map(|point| std::mem::replace(&mut at, point.at).distance(point.at))
        .sum()
}
