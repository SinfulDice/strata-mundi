//! Climbing ropes, ladders and the open trapdoor above a ladder.

use super::body::{Body, MoveInput};
use super::{Solids, Terrain};
use crate::content::Face;
use glam::{DVec2, DVec3};

/// How a block is climbed.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Climb {
    /// Hanging free in its cell (rope, folding ladder).
    Rope,
    /// Fixed to this side (ladder).
    Side(Face),
    /// Climbed only in line with a ladder fixed to the same side right below (open
    /// trapdoor).
    AboveLadder(Face),
}

/// Blocks per second up a rope or a ladder (the speed of climbing walls), and the
/// slowest slide down it: slower than a fall (`FALLING_SPEED`), so no fall damage.
const CLIMB_SPEED: f64 = 2.4;
const SLIDE_SPEED: f64 = 2.0;
/// Part of the wished motion that must go toward the side of a ladder (within 60°):
/// walking past it is not climbing it.
const TOWARD: f64 = 0.5;
/// How far ahead a wall stops who pushes against it.
const REACH: f64 = 0.1;

/// After moving on dry land, in something climbed: jumping, pushing toward the side it
/// is fixed to or being stopped by a wall climbs; sneaking holds on; anything else slides
/// down slowly.
pub(super) fn climb(
    body: &mut Body,
    input: &MoveInput,
    wish: DVec2,
    terrain: &impl Terrain,
    solid: &impl Solids,
) {
    if !on_climbable(body, terrain) {
        return;
    }
    let pushed = holds(body, terrain)
        .flatten()
        .any(|side| pushes_toward(wish, side));
    body.velocity.y = if input.jump || pushed || stopped(body, wish, solid) {
        body.velocity.y.max(CLIMB_SPEED)
    } else if input.sneak {
        0.0
    } else {
        body.velocity.y.max(-SLIDE_SPEED)
    };
}

/// Whether the body is in something climbed: a ladder, a rope.
pub fn on_climbable(body: &Body, terrain: &impl Terrain) -> bool {
    holds(body, terrain).next().is_some()
}

/// The side each climbed block around the body is fixed to, if any.
fn holds(body: &Body, terrain: &impl Terrain) -> impl Iterator<Item = Option<Face>> {
    cells(body).filter_map(|(x, y, z)| match terrain.climb(x, y, z)? {
        Climb::Rope => Some(None),
        Climb::Side(side) => Some(Some(side)),
        Climb::AboveLadder(side) => {
            let below = terrain.climb(x, y - 1, z);
            (below == Some(Climb::Side(side))).then_some(Some(side))
        }
    })
}

/// The cells the body is in.
fn cells(body: &Body) -> impl Iterator<Item = (i32, i32, i32)> + use<> {
    let bounds = body.aabb();
    let min = bounds.min.floor().as_ivec3();
    let max = (bounds.max.ceil().as_ivec3() - 1).max(min);
    (min.x..=max.x).flat_map(move |x| {
        (min.y..=max.y).flat_map(move |y| (min.z..=max.z).map(move |z| (x, y, z)))
    })
}

fn pushes_toward(wish: DVec2, side: Face) -> bool {
    let (x, _, z) = side.offset();
    let toward = wish.dot(DVec2::new(f64::from(x), f64::from(z)));
    toward > 0.0 && toward >= wish.length() * TOWARD
}

/// A wall stands where the body mostly heads (grazing one beside it does not count).
fn stopped(body: &Body, wish: DVec2, solid: &impl Solids) -> bool {
    let ahead = match wish.x.abs() > wish.y.abs() {
        true => DVec3::X * wish.x.signum(),
        false => DVec3::Z * wish.y.signum(),
    };
    wish != DVec2::ZERO && body.aabb().translated(ahead * REACH).collides(solid)
}

#[cfg(test)]
#[path = "climb_tests.rs"]
mod tests;
