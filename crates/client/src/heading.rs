//! Finding one's way: the heading strip at the top of the screen (cardinal points and
//! landmarks, Skyrim-like), the lines of a compass or a clock held in hand, and the
//! coordinates. Pure functions; the HUD draws what they give.

use glam::DVec3;
use std::f32::consts::{PI, TAU};
use strata_core::id::Identifier;
use strata_protocol::Landmark;

/// Half of the field the strip covers, on each side of the view (radians).
pub const HALF_SPAN: f32 = PI / 2.0;

/// The eight points, from north clockwise, by translation key.
const POINTS: [&str; 8] = [
    "heading-n",
    "heading-ne",
    "heading-e",
    "heading-se",
    "heading-s",
    "heading-sw",
    "heading-w",
    "heading-nw",
];

/// Radians clockwise from north (-Z) of `to` seen from `from`: 0 north, π/2 east.
pub fn bearing(from: DVec3, to: DVec3) -> f32 {
    (to.x - from.x).atan2(from.z - to.z) as f32
}

/// `angle` brought between -π and π.
fn wrap(angle: f32) -> f32 {
    (angle + PI).rem_euclid(TAU) - PI
}

/// Where `bearing` falls on the strip of a player looking at `yaw`: -1 at the left edge,
/// 1 at the right, `None` out of the strip.
pub fn strip_position(bearing: f32, yaw: f32, half_span: f32) -> Option<f32> {
    let offset = wrap(bearing - yaw);
    (offset.abs() <= half_span).then(|| offset / half_span)
}

/// One mark on the strip.
#[derive(Debug, Clone, PartialEq)]
pub struct StripMark {
    /// -1 (left edge) to 1 (right edge).
    pub at: f32,
    pub kind: MarkKind,
}

#[derive(Debug, Clone, PartialEq)]
pub enum MarkKind {
    /// A cardinal or intercardinal point, by translation key; `major` for N, E, S, W.
    Point { key: &'static str, major: bool },
    /// A small tick between the points.
    Tick,
    /// A landmark of this kind (`strata:bed`…), drawn as a coloured diamond.
    Landmark(Identifier),
}

/// Every mark in view for a player at `eyes` looking at `yaw`: points every 45°, ticks
/// every 15°, then the landmarks (drawn last, over the points).
pub fn strip_marks(eyes: DVec3, yaw: f32, landmarks: &[Landmark]) -> Vec<StripMark> {
    let mut marks = Vec::new();
    for step in 0..24u8 {
        let bearing = f32::from(step) * TAU / 24.0;
        let Some(at) = strip_position(bearing, yaw, HALF_SPAN) else {
            continue;
        };
        let kind = if step % 3 == 0 {
            let point = usize::from(step / 3);
            MarkKind::Point {
                key: POINTS[point],
                major: point % 2 == 0,
            }
        } else {
            MarkKind::Tick
        };
        marks.push(StripMark { at, kind });
    }
    for landmark in landmarks {
        let at = strip_position(bearing(eyes, landmark.position.into()), yaw, HALF_SPAN);
        marks.extend(at.map(|at| StripMark {
            at,
            kind: MarkKind::Landmark(landmark.kind.clone()),
        }));
    }
    marks
}

/// Where the compass points, relative to the player, by translation key.
pub fn direction_key(bearing: f32, yaw: f32) -> &'static str {
    let offset = wrap(bearing - yaw);
    let quarter = PI / 4.0;
    match offset {
        o if o.abs() <= quarter => "compass-ahead",
        o if o.abs() >= 3.0 * quarter => "compass-behind",
        o if o > 0.0 => "compass-right",
        _ => "compass-left",
    }
}

/// Horizontal distance in whole blocks.
pub fn distance(from: DVec3, to: DVec3) -> u64 {
    let flat = DVec3::new(to.x - from.x, 0.0, to.z - from.z);
    flat.length().round() as u64
}

/// Hours and minutes on a clock: sunrise at 6:00, as many hours in a day as on Earth.
pub fn clock_time(fraction_of_day: f64) -> (u32, u32) {
    let minutes = ((fraction_of_day.rem_euclid(1.0) * 24.0 * 60.0) as u32 + 6 * 60) % (24 * 60);
    (minutes / 60, minutes % 60)
}

/// Whole block coordinates of the feet: `x y z`.
pub fn coordinates(feet: DVec3) -> [i64; 3] {
    [feet.x, feet.y, feet.z].map(|v| v.floor() as i64)
}

#[cfg(test)]
#[allow(clippy::unwrap_used)]
mod tests {
    use super::*;

    fn landmark(kind: &str, x: f64, z: f64) -> Landmark {
        Landmark {
            kind: kind.parse().unwrap(),
            position: [x, 64.0, z],
        }
    }

    #[test]
    fn bearings_turn_clockwise_from_north() {
        let at = DVec3::ZERO;
        assert!(bearing(at, DVec3::new(0.0, 0.0, -5.0)).abs() < 1e-6);
        assert!((bearing(at, DVec3::new(5.0, 0.0, 0.0)) - PI / 2.0).abs() < 1e-6);
        assert!((bearing(at, DVec3::new(0.0, 0.0, 5.0)).abs() - PI).abs() < 1e-6);
        assert!((bearing(at, DVec3::new(-5.0, 0.0, 0.0)) + PI / 2.0).abs() < 1e-6);
    }

    #[test]
    fn the_strip_shows_what_is_ahead_and_wraps_around_north() {
        assert_eq!(strip_position(0.0, 0.0, HALF_SPAN), Some(0.0));
        let east = strip_position(PI / 2.0, 0.0, HALF_SPAN);
        assert!(east.is_some_and(|at| (at - 1.0).abs() < 1e-6));
        assert_eq!(strip_position(PI, 0.0, HALF_SPAN), None, "behind");
        let north_seen_from_nnw = strip_position(0.1, TAU - 0.1, HALF_SPAN);
        assert!(north_seen_from_nnw.is_some_and(|at| at > 0.0 && at < 0.2));
    }

    #[test]
    fn facing_north_the_strip_shows_west_north_east_and_the_bed_ahead() {
        let bed = landmark("strata:bed", 0.0, -100.0);
        let behind = landmark("strata:spawn", 0.0, 100.0);
        let marks = strip_marks(DVec3::ZERO, 0.0, &[bed, behind]);
        let points: Vec<&str> = (marks.iter())
            .filter_map(|m| match m.kind {
                MarkKind::Point { key, major: true } => Some(key),
                _ => None,
            })
            .collect();
        assert_eq!(points, ["heading-n", "heading-e", "heading-w"]);
        let landmarks: Vec<&StripMark> = (marks.iter())
            .filter(|m| matches!(m.kind, MarkKind::Landmark(_)))
            .collect();
        assert_eq!(landmarks.len(), 1, "the spawn behind is out of view");
        assert!(landmarks[0].at.abs() < 1e-6);
    }

    #[test]
    fn the_compass_says_where_to_turn() {
        assert_eq!(direction_key(0.0, 0.0), "compass-ahead");
        assert_eq!(direction_key(PI / 2.0, 0.0), "compass-right");
        assert_eq!(direction_key(-PI / 2.0, 0.0), "compass-left");
        assert_eq!(direction_key(PI, 0.0), "compass-behind");
        assert_eq!(direction_key(0.0, TAU - 0.2), "compass-ahead");
    }

    #[test]
    fn the_clock_starts_the_day_at_six() {
        assert_eq!(clock_time(0.0), (6, 0));
        assert_eq!(clock_time(0.25), (12, 0));
        assert_eq!(clock_time(0.75), (0, 0));
        assert_eq!(clock_time(1.5), (18, 0));
    }

    #[test]
    fn coordinates_are_the_block_of_the_feet() {
        assert_eq!(coordinates(DVec3::new(-0.5, 64.0, 12.9)), [-1, 64, 12]);
        assert_eq!(distance(DVec3::ZERO, DVec3::new(3.0, 50.0, 4.0)), 5);
    }
}
