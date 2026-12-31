//! What the player's body looks like it is doing, from what is known of it.

use strata_core::physics::{Body, Terrain, on_climbable};
use strata_core::rig::Stance;
use strata_protocol::Posture;

/// Height of the chest above the feet: under water there, the body swims.
const CHEST: f64 = 1.1;
/// Slower than this (blocks per second), a body in water treads it.
const SWIM_SPEED: f64 = 0.8;
/// Off the ground for less than this (seconds) is still walking: stairs, small steps.
const AIRBORNE_AFTER: f32 = 0.12;

/// `off_ground`: seconds since the body last stood on something.
pub fn posture_of(body: &Body, off_ground: f32, terrain: &impl Terrain) -> Posture {
    let chest = body.position.with_y(body.position.y + CHEST).floor();
    let (x, y, z) = (chest.x as i32, chest.y as i32, chest.z as i32);
    let in_water = terrain.liquid(x, y, z).is_some();
    let climbing = on_climbable(body, terrain) && !body.on_ground && !body.flying;
    if climbing {
        Posture::Climbing
    } else if in_water && !body.flying && body.velocity.length() > SWIM_SPEED {
        Posture::Swimming
    } else if body.flying || (!body.on_ground && off_ground > AIRBORNE_AFTER) {
        Posture::Airborne
    } else {
        Posture::Standing
    }
}

pub fn stance_of(posture: Posture) -> Stance {
    match posture {
        Posture::Standing => Stance::Ground,
        Posture::Airborne => Stance::Air,
        Posture::Swimming => Stance::Swim,
        Posture::Climbing | Posture::Hanging => Stance::Climb,
        Posture::Sitting => Stance::Rest,
        Posture::Lying => Stance::Lie,
        Posture::Riding => Stance::Ride,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use glam::DVec3;
    use strata_core::content::{Face, LiquidMotion};
    use strata_core::physics::{Climb, LiquidCell, TerrainFns};

    fn body(on_ground: bool, speed: f64) -> Body {
        let mut body = Body::at(DVec3::new(0.5, 0.0, 0.5));
        body.on_ground = on_ground;
        body.velocity = DVec3::new(speed, 0.0, 0.0);
        body
    }

    fn posture(body: &Body, off_ground: f32, water: i32, ladder: bool) -> Posture {
        let terrain = TerrainFns {
            solid: |_: i32, y: i32, _: i32| y < 0,
            liquid: |_: i32, y: i32, _: i32| {
                ((0..water).contains(&y)).then(|| LiquidCell {
                    motion: LiquidMotion::default(),
                    surface: 1.0,
                })
            },
            climb: |_: i32, _: i32, _: i32| ladder.then_some(Climb::Side(Face::North)),
        };
        posture_of(body, off_ground, &terrain)
    }

    #[test]
    fn on_land() {
        assert_eq!(posture(&body(true, 4.0), 0.0, 0, false), Posture::Standing);
        assert_eq!(
            posture(&body(false, 4.0), 0.05, 0, false),
            Posture::Standing
        );
        assert_eq!(posture(&body(false, 4.0), 0.5, 0, false), Posture::Airborne);
        let mut flying = body(false, 10.0);
        flying.flying = true;
        assert_eq!(posture(&flying, 0.0, 9, true), Posture::Airborne);
    }

    #[test]
    fn in_water_and_on_ladders() {
        assert_eq!(posture(&body(true, 3.0), 0.0, 1, false), Posture::Standing);
        assert_eq!(posture(&body(false, 3.0), 1.0, 3, false), Posture::Swimming);
        assert_eq!(posture(&body(false, 0.1), 1.0, 3, false), Posture::Airborne);
        assert_eq!(posture(&body(false, 1.0), 1.0, 0, true), Posture::Climbing);
        assert_eq!(posture(&body(true, 1.0), 0.0, 0, true), Posture::Standing);
    }
}
