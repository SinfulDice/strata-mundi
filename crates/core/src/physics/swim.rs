//! Moving inside a liquid: slower, sinking slowly, rising while jump is held.

use super::body::{Body, TICK};
use super::gait::GRAVITY;
use super::{Solids, Terrain};
use crate::content::LiquidMotion;
use glam::{DVec2, DVec3};

/// Fraction of the gap to the wished horizontal velocity closed each tick.
const SWIM_GRIP: f64 = 0.25;
/// Upward speed gained each tick while jump is held (m/s).
const SWIM_UP: f64 = 0.8;
/// Speed given when swimming against a bank that can be climbed (Minecraft's 0.3 b/t).
const CLIMB_OUT_SPEED: f64 = 6.0;
const CLIMB_OUT_PROBE: f64 = 0.6;
const CLIMB_OUT_REACH: f64 = 0.1;
/// Part of the wished motion that must go toward the bank (within 60°).
const TOWARD: f64 = 0.5;

/// A liquid in one cell: how it moves bodies and where its surface is.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct LiquidCell {
    pub motion: LiquidMotion,
    /// Surface height inside the cell, 0 to 1.
    pub surface: f64,
}

/// The thickest liquid the body is in, if any.
pub fn immersion(body: &Body, terrain: &impl Terrain) -> Option<LiquidMotion> {
    let aabb = body.aabb();
    let mut thickest: Option<LiquidMotion> = None;
    for x in aabb.cells(0) {
        for y in aabb.cells(1) {
            for z in aabb.cells(2) {
                let Some(cell) = terrain.liquid(x, y, z) else {
                    continue;
                };
                let touched = aabb.min.y < f64::from(y) + cell.surface;
                if touched && thickest.is_none_or(|t| cell.motion.drag < t.drag) {
                    thickest = Some(cell.motion);
                }
            }
        }
    }
    thickest
}

/// How far below the lip of the next cell a liquid may stand and still pour there.
const FALL: f64 = 1.0;
/// Fraction of the normal gravity on an aquatic body whose back is out of the water.
const BREACH: f64 = 0.5;

/// The velocity a flowing liquid carries a body at: down the slope of its surface, like
/// someone swimming that way at `LiquidMotion::current`.
pub fn drift(body: &Body, motion: LiquidMotion, terrain: &impl Terrain) -> DVec2 {
    if motion.current <= 0.0 {
        return DVec2::ZERO;
    }
    let feet = body.position + DVec3::Y * CLIMB_OUT_REACH;
    let cell = feet.floor().as_ivec3();
    let Some(here) = terrain.liquid(cell.x, cell.y, cell.z) else {
        return DVec2::ZERO;
    };
    let slope: DVec2 = [(1, 0), (-1, 0), (0, 1), (0, -1)]
        .into_iter()
        .map(|(dx, dz)| {
            let (x, z) = (cell.x + dx, cell.z + dz);
            let drop = match terrain.liquid(x, cell.y, z) {
                Some(there) => here.surface - there.surface,
                None if terrain.solid(x, cell.y, z) => 0.0,
                None => (terrain.liquid(x, cell.y - 1, z))
                    .map_or(0.0, |below| here.surface + FALL - below.surface),
            };
            DVec2::new(f64::from(dx), f64::from(dz)) * drop
        })
        .sum();
    slope.normalize_or_zero() * motion.current
}

/// How far the surface of the liquid it stands in is above its feet.
pub fn depth(body: &Body, terrain: &impl Terrain) -> f64 {
    let feet = body.position;
    let cell = feet.floor().as_ivec3();
    let top = (feet.y + body.stature.height).floor() as i32 + 1;
    let mut surface = feet.y;
    for y in cell.y..=top {
        let Some(liquid) = terrain.liquid(cell.x, y, cell.z) else {
            break;
        };
        surface = f64::from(y) + liquid.surface;
    }
    (surface - feet.y).max(0.0)
}

/// Slower than this towards where it goes, a body is stopped.
const STOPPED: f64 = 0.1;

/// Held back by something, a bank perhaps: a swimmer rises to climb on it.
pub fn held_back(velocity: DVec3, heading: DVec2) -> bool {
    let velocity = DVec2::new(velocity.x, velocity.z);
    (heading.try_normalize()).is_some_and(|heading| velocity.dot(heading) < STOPPED)
}

/// Whether a point is in a liquid: a liquid under more of it fills its whole cell.
pub fn is_under(point: DVec3, terrain: &impl Terrain) -> bool {
    let cell = point.floor().as_ivec3();
    (terrain.liquid(cell.x, cell.y, cell.z)).is_some_and(|liquid| {
        point.y < f64::from(cell.y) + liquid.surface
            || terrain.liquid(cell.x, cell.y + 1, cell.z).is_some()
    })
}

/// An aquatic body goes where it wishes, up and down too; its back out of the water, it
/// comes down.
pub fn dive(body: &mut Body, wish: DVec2, rise: f64, terrain: &impl Terrain) {
    let back = (body.aabb().max - DVec3::Y * CLIMB_OUT_REACH).y;
    let covered = is_under(body.position.with_y(back), terrain);
    body.velocity.x += (wish.x - body.velocity.x) * SWIM_GRIP;
    body.velocity.z += (wish.y - body.velocity.z) * SWIM_GRIP;
    let rise = if covered { rise } else { rise.min(0.0) };
    body.velocity.y += (rise - body.velocity.y) * SWIM_GRIP;
    if !covered {
        body.velocity.y -= GRAVITY * BREACH * TICK;
    }
}

pub fn steer(body: &mut Body, wish: DVec2, rise: f64) {
    body.velocity.x += (wish.x - body.velocity.x) * SWIM_GRIP;
    body.velocity.z += (wish.y - body.velocity.z) * SWIM_GRIP;
    body.velocity.y += SWIM_UP * rise;
}

/// After moving: reduced gravity, then the liquid's drag on every axis.
pub fn sink(body: &mut Body, motion: LiquidMotion) {
    body.velocity.y -= GRAVITY * motion.gravity * TICK;
    body.velocity *= motion.drag;
}

/// Swimming against a bank whose top is free a little higher up: a push to climb out.
pub fn climb_out(body: &mut Body, wish: DVec2, solid: &impl Solids) {
    let ahead = wish.normalize_or_zero() * CLIMB_OUT_REACH;
    let against = [DVec3::X * ahead.x, DVec3::Z * ahead.y]
        .into_iter()
        .filter(|way| way.length() > CLIMB_OUT_REACH * TOWARD)
        .any(|way| {
            let way = way.normalize() * CLIMB_OUT_REACH;
            body.aabb().translated(way).collides(solid)
        });
    let raised = body
        .aabb()
        .translated(DVec3::new(ahead.x, CLIMB_OUT_PROBE, ahead.y));
    if against && !raised.collides(solid) {
        body.velocity.y = body.velocity.y.max(CLIMB_OUT_SPEED);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::physics::{MoveInput, MovementSettings, step};

    /// Water from y = 0 to y = 9 (surface 1 block above y = 9) over a floor at y = 0, and
    /// a bank at x ≥ 5 rising to y = 9: its top is just above the water.
    struct Pool {
        motion: LiquidMotion,
    }

    impl Terrain for Pool {
        fn solid(&self, x: i32, y: i32, _z: i32) -> bool {
            y < 0 || (x >= 5 && y < 9)
        }

        fn liquid(&self, x: i32, y: i32, _z: i32) -> Option<LiquidCell> {
            ((0..9).contains(&y) && x < 5).then_some(LiquidCell {
                motion: self.motion,
                surface: 1.0,
            })
        }
    }

    const WATER: LiquidMotion = LiquidMotion {
        speed: 0.5,
        drag: 0.8,
        gravity: 0.15,
        current: 0.0,
    };
    const LAVA: LiquidMotion = LiquidMotion {
        speed: 0.25,
        drag: 0.5,
        gravity: 0.25,
        current: 0.0,
    };

    fn settings() -> MovementSettings {
        MovementSettings {
            can_fly: true,
            step_up: true,
            auto_jump: false,
            speed: 1.0,
            ..MovementSettings::default()
        }
    }

    fn run(body: &mut Body, input: MoveInput, pool: &Pool, ticks: u32) {
        for _ in 0..ticks {
            step(body, &input, &settings(), pool);
        }
    }

    fn swimmer(y: f64) -> Body {
        Body::at(DVec3::new(0.5, y, 0.5))
    }

    #[test]
    fn sinks_slowly_without_input() {
        let pool = Pool { motion: WATER };
        let mut body = swimmer(6.0);
        run(&mut body, MoveInput::default(), &pool, 20);
        let speed = -body.velocity.y;
        assert!((0.3..2.0).contains(&speed), "sinking at {speed} m/s");
        assert!(body.position.y > 3.0, "{}", body.position.y);
        run(&mut body, MoveInput::default(), &pool, 200);
        assert!(body.on_ground && body.position.y.abs() < 1e-6);
    }

    #[test]
    fn holding_jump_rises_to_the_surface_and_floats() {
        let pool = Pool { motion: WATER };
        let mut body = swimmer(0.0);
        let jump = MoveInput {
            jump: true,
            ..MoveInput::default()
        };
        run(&mut body, jump, &pool, 20);
        assert!(body.velocity.y > 1.0, "rising: {}", body.velocity.y);
        run(&mut body, jump, &pool, 200);
        let y = body.position.y;
        assert!((7.0..9.5).contains(&y), "bobbing at the surface: {y}");
    }

    #[test]
    fn water_slows_and_lava_slows_more() {
        let west = MoveInput {
            wish: [0.0, 1.0],
            yaw: -std::f32::consts::FRAC_PI_2,
            ..MoveInput::default()
        };
        let distance = |motion| {
            let pool = Pool { motion };
            let mut body = swimmer(0.0);
            run(&mut body, west, &pool, 40);
            0.5 - body.position.x
        };
        let dry = {
            let mut body = swimmer(0.0);
            for _ in 0..40 {
                step(&mut body, &west, &settings(), &|_, y, _| y < 0);
            }
            0.5 - body.position.x
        };
        let (water, lava) = (distance(WATER), distance(LAVA));
        assert!(water < dry * 0.6, "water {water} vs dry {dry}");
        assert!(lava < water * 0.7, "lava {lava} vs water {water}");
        assert!(lava > 0.5, "still moving in lava: {lava}");
    }

    #[test]
    fn swimming_against_the_bank_climbs_out() {
        let pool = Pool { motion: WATER };
        let mut body = swimmer(8.2);
        let east = MoveInput {
            wish: [0.0, 1.0],
            yaw: std::f32::consts::FRAC_PI_2,
            jump: true,
            ..MoveInput::default()
        };
        run(&mut body, east, &pool, 60);
        assert!(
            body.position.x > 5.0 && body.position.y >= 9.0 - 1e-6,
            "{:?}",
            body.position
        );
    }

    #[test]
    fn flying_ignores_the_water() {
        let pool = Pool { motion: WATER };
        let mut body = swimmer(4.0);
        body.flying = true;
        run(&mut body, MoveInput::default(), &pool, 20);
        assert!((body.position.y - 4.0).abs() < 1e-3 && body.flying);
    }
}
