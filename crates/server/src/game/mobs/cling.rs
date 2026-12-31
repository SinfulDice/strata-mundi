//! Holding on to walls: who climbs them neither falls nor slides along one, and lets itself
//! down it when it wants to.

use crate::ecs::MoveIntent;
use glam::{DVec2, DVec3};
use strata_core::content::MobDef;
use strata_core::physics::{Body, Terrain};

/// Up or down a wall, in blocks per second: as fast as up a ladder.
pub(super) const WALL_SPEED: f64 = 2.4;
/// How near a wall it holds on to it, and the height of the body that must be against it.
const REACH: f64 = 0.15;
const LEGS: f64 = 0.5;
/// A fall or a push faster than this tears it off, in blocks per second.
const TORN: f64 = 9.0;
const SIDES: [DVec2; 4] = [DVec2::X, DVec2::Y, DVec2::NEG_X, DVec2::NEG_Y];

/// The way to the wall it now holds on to, if any.
pub(super) fn cling(
    body: &mut Body,
    intent: &MoveIntent,
    def: &MobDef,
    terrain: &impl Terrain,
) -> Option<DVec2> {
    let torn = body.velocity.length() > TORN.max(def.run * 1.5);
    if body.on_ground || torn {
        return None;
    }
    let wall = wall_beside(body, intent.heading, terrain)?;
    // Leaping, it does not catch the wall it leaves.
    if body.velocity.y <= 0.0 {
        body.velocity.y = -WALL_SPEED * f64::from(-intent.rise.min(0.0));
    }
    let speed = if intent.run { def.run } else { def.walk };
    let wish = intent.heading * speed.min(WALL_SPEED);
    let flat = DVec2::new(body.velocity.x, body.velocity.z);
    let flat = flat + (wish - flat) * def.acceleration;
    body.velocity = DVec3::new(flat.x, body.velocity.y, flat.y);
    Some(wall)
}

/// The side of the wall right beside it, the one it heads for first.
fn wall_beside(body: &Body, heading: DVec2, terrain: &impl Terrain) -> Option<DVec2> {
    let mut space = body.aabb();
    space.max.y = space.min.y + LEGS.min(body.stature.height);
    let touches = |side: &DVec2| {
        let aside = DVec3::new(side.x, 0.0, side.y) * REACH;
        (space.translated(aside)).collides(&|x, y, z| terrain.shape(x, y, z))
    };
    (SIDES.into_iter().filter(touches)).max_by(|a, b| a.dot(heading).total_cmp(&b.dot(heading)))
}
