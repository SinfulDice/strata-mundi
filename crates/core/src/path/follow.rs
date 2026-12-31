//! Going along a route: which way to push at each tick, and whether it gets anywhere.

use super::probe::Probe;
use super::{Grid, Route, Step, Walker, Waypoint};
use crate::coords::BlockPos;
use crate::physics::Body;
use glam::{DVec2, DVec3};

/// It aims this far ahead on its line, so that it comes back to it gently.
const AHEAD: f64 = 0.6;
/// A point is passed this close to it, and this far aside of the line at most.
const PASSED: f64 = 0.15;
const ASIDE: f64 = 0.5;
/// Height within which a point is reached.
const LEVEL: f64 = 0.6;
/// This far from its line, it was pushed off it.
const ASTRAY: f64 = 1.3;
/// Ticks without getting any closer before it gives up, and the least that counts.
const PATIENCE: u16 = 40;
const CLOSER: f64 = 0.05;
/// Seconds of its speed over which it slows down to stop or before a drop.
const BRAKES: f64 = 0.25;
const SLOWEST: f64 = 0.2;
/// Share of its speed with which it presses against the wall it is on.
const HOLD: f64 = 0.5;
/// Closer than this to a door, it waits for it to open.
const DOORSTEP: f64 = 1.6;

/// Where it is on its route.
#[derive(Debug, Clone, PartialEq)]
pub struct Follow {
    pub route: Route,
    /// The point it goes to.
    next: usize,
    /// The one it comes from.
    from: DVec3,
    closest: f64,
    waited: u16,
}

/// What to do this tick.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct Stride {
    /// Direction seen from above; its length is the share of the full speed.
    pub heading: DVec2,
    /// Up (1) or down (-1).
    pub rise: f32,
    pub jump: bool,
    /// Never at the running speed here.
    pub careful: bool,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Progress {
    Going(Stride),
    /// This door has to open first.
    AtDoor(BlockPos),
    /// At the last point.
    Done,
    /// It does not get any further.
    Stuck,
    /// Pushed or fallen off its route.
    Astray,
}

fn flat(offset: DVec3) -> DVec2 {
    DVec2::new(offset.x, offset.z)
}

fn distance_to_leg(feet: DVec3, from: DVec3, to: DVec3) -> f64 {
    let leg = to - from;
    let along = (feet - from).dot(leg) / leg.length_squared().max(1e-9);
    feet.distance(from + leg * along.clamp(0.0, 1.0))
}

impl Follow {
    /// Along `route`, found from `feet`.
    pub fn new(route: Route, feet: DVec3) -> Self {
        Self {
            route,
            next: 0,
            from: feet,
            closest: f64::INFINITY,
            waited: 0,
        }
    }

    /// Along `route`, found from `start`, by a body now at `feet`: the legs it is past are
    /// left out. `None` when it is too far off.
    pub fn joining(route: Route, start: DVec3, feet: DVec3) -> Option<Self> {
        let (mut from, mut joined) = (start, None);
        for (next, point) in route.points.iter().enumerate() {
            let off = distance_to_leg(feet, from, point.at);
            if off > if next == 0 { ASTRAY } else { ASIDE } {
                break;
            }
            joined = Some((next, from));
            from = point.at;
        }
        if route.points.is_empty() {
            return Some(Self::new(route, start));
        }
        let (next, from) = joined?;
        Some(Self {
            next,
            ..Self::new(route, from)
        })
    }

    /// The points left, the next one first.
    pub fn ahead(&self) -> &[Waypoint] {
        self.route.points.get(self.next..).unwrap_or_default()
    }

    /// Not stuck: it is busy with the door before it.
    pub fn keep_busy(&mut self) {
        self.waited = 0;
    }

    /// Blocks left to go.
    pub fn left(&self, feet: DVec3) -> f64 {
        let mut at = feet;
        let legs = self.ahead().iter();
        legs.map(|point| std::mem::replace(&mut at, point.at).distance(point.at))
            .sum()
    }

    /// Whether the blocks still let it through.
    pub fn holds(&self, grid: &impl Grid, walker: &Walker) -> bool {
        let route = &self.route;
        route.holds(grid, walker, self.from, self.next, usize::MAX)
    }

    /// `speed`: blocks per second it goes at.
    pub fn step(&mut self, body: &Body, walker: &Walker, speed: f64, grid: &impl Grid) -> Progress {
        while let Some(&point) = self.ahead().first() {
            if !self.is_past(body, walker, &point) {
                return self.towards(body, walker, &point, speed, grid);
            }
            self.from = point.at;
            self.next += 1;
            (self.closest, self.waited) = (f64::INFINITY, 0);
        }
        Progress::Done
    }

    /// How far along and aside of the line to `point` the body is, and its length.
    fn on_line(&self, feet: DVec3, point: &Waypoint) -> (f64, f64, f64) {
        let line = flat(point.at - self.from);
        let (way, offset) = (line.normalize_or_zero(), flat(feet - self.from));
        let along = offset.dot(way);
        (along, (offset - way * along).length(), line.length())
    }

    fn is_past(&self, body: &Body, walker: &Walker, point: &Waypoint) -> bool {
        let feet = body.position;
        let (along, aside, length) = self.on_line(feet, point);
        let height = feet.y - point.at.y;
        if walker.is_free() {
            let line = point.at - self.from;
            let past = (feet - point.at).dot(line.normalize_or_zero()) >= -PASSED;
            return past && feet.distance(point.at) <= ASIDE;
        }
        let there = along >= length - PASSED && aside <= ASIDE;
        there
            && match point.step {
                Step::Climb => height.abs() <= 0.3 || (body.on_ground && height.abs() <= LEVEL),
                Step::Jump => (-0.05..=LEVEL).contains(&height) && body.on_ground,
                Step::Swim => height.abs() <= LEVEL,
                _ => height.abs() <= LEVEL && (body.on_ground || height >= 0.0),
            }
    }

    fn towards(
        &mut self,
        body: &Body,
        walker: &Walker,
        point: &Waypoint,
        speed: f64,
        grid: &impl Grid,
    ) -> Progress {
        let feet = body.position;
        let (along, aside, length) = self.on_line(feet, point);
        let fell = body.on_ground && feet.y < point.at.y.min(self.from.y) - 1.0;
        if aside > ASTRAY || fell || along < -ASTRAY {
            return Progress::Astray;
        }
        let shut = |door: &BlockPos| grid.block(door.x, door.y, door.z).opened.is_some();
        if let Some(door) = point.door.filter(shut)
            && length - along < DOORSTEP
        {
            self.waited += 1;
            return match self.waited > PATIENCE {
                true => Progress::Stuck,
                false => Progress::AtDoor(door),
            };
        }
        let away = feet.distance(point.at);
        if away < self.closest - CLOSER {
            (self.closest, self.waited) = (away, 0);
        } else {
            self.waited += 1;
            if self.waited > PATIENCE {
                return Progress::Stuck;
            }
        }
        Progress::Going(match walker.is_free() {
            true => self.glide(feet, point, speed),
            false => self.walk(body, walker, point, (along, length), (speed, grid)),
        })
    }

    /// Straight at a point on the line a little ahead, in three dimensions.
    fn glide(&self, feet: DVec3, point: &Waypoint, speed: f64) -> Stride {
        let line = point.at - self.from;
        let way = line.normalize_or_zero();
        let along = (feet - self.from).dot(way);
        let aim = self.from + way * (along + AHEAD).clamp(0.0, line.length());
        let push = (aim - feet).normalize_or_zero() * self.pace(feet, speed);
        Stride {
            heading: flat(push),
            rise: push.y as f32,
            ..Stride::default()
        }
    }

    /// Full speed, but for the last steps.
    fn pace(&self, feet: DVec3, speed: f64) -> f64 {
        match self.ahead() {
            [last] => (feet.distance(last.at) / (speed * BRAKES)).clamp(SLOWEST, 1.0),
            _ => 1.0,
        }
    }

    fn walk(
        &self,
        body: &Body,
        walker: &Walker,
        point: &Waypoint,
        (along, length): (f64, f64),
        (speed, grid): (f64, &impl Grid),
    ) -> Stride {
        let feet = body.position;
        let up = point.at.y - feet.y;
        let way = flat(point.at - self.from).normalize_or_zero();
        let aim = flat(self.from) + way * (along + AHEAD).clamp(0.0, length);
        let push = aim - flat(feet);
        let mut stride = Stride {
            // Right on it, a hair aside: no use turning around.
            heading: match push.length() > 0.05 {
                true => push.normalize() * self.pace(feet, speed),
                false => DVec2::ZERO,
            },
            ..Stride::default()
        };
        match point.step {
            Step::Jump => stride.jump = up > 0.1,
            Step::Climb if walker.climbs_walls() => {
                stride.jump = up > 0.1;
                let wall = Probe::new(grid, walker).wall_beside(point.at);
                let against = |(x, z)| DVec2::new(f64::from(x), f64::from(z));
                // Still on the ledge, that would keep it there.
                let leaves = body.on_ground && up < 0.0;
                if let Some(wall) = wall.map(against).filter(|_| !leaves) {
                    // Close against it all the way, or it would lose its hold.
                    let goes_on = length - along > PASSED;
                    let ahead = if goes_on { stride.heading } else { DVec2::ZERO };
                    stride.heading = (ahead + wall * HOLD).clamp_length_max(1.0);
                }
            }
            Step::Climb if up > 0.0 => {
                stride.jump = true;
                if way == DVec2::ZERO {
                    let wall = Probe::new(grid, walker).wall_beside(point.at);
                    let against = |(x, z)| DVec2::new(f64::from(x), f64::from(z));
                    stride.heading = wall.map_or(stride.heading, against);
                }
            }
            Step::Swim if up > 0.05 => stride.rise = 1.0,
            _ => {}
        }
        let cell = feet.floor().as_ivec3();
        let wet = grid.block(cell.x, cell.y, cell.z).liquid > 0;
        // Out of any liquid, lava too.
        if up > 0.05 && wet {
            stride.rise = 1.0;
        } else if up < -0.05 && !wet && walker.climbs_walls() {
            // It lets itself down the wall it holds on to.
            stride.rise = -1.0;
        }
        // A drop is walked off, not leapt off; in the air, it steers to where it lands.
        let drops = |point: &Waypoint| point.step == Step::Drop;
        if drops(point) || point.step == Step::Climb && up < 0.0 {
            stride.careful = true;
        } else if let [_, next, ..] = self.ahead() {
            let lets_go = next.step == Step::Climb && next.at.y < point.at.y;
            stride.careful = (drops(next) || lets_go) && length - along < speed * BRAKES;
        }
        stride
    }
}
