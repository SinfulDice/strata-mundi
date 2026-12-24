//! A body caught inside a block (a door closed on it, sand settled there, a block put
//! down) goes to the nearest free place.

use super::{Aabb, Solids};
use crate::physics::Body;
use glam::DVec3;

/// Farthest a body is pushed out of a block, in blocks.
const REACH: f64 = 1.25;
const CLEARANCE: f64 = 1e-6;

/// Takes the body out of the blocks it overlaps; `false` when it stays caught (or was
/// free).
pub fn free_body(body: &mut Body, solid: &impl Solids) -> bool {
    let space = body.aabb();
    let Some(blocks) = space.overlapped(solid) else {
        return false;
    };
    let mut ways = [
        DVec3::Y * (blocks.max.y - space.min.y),
        DVec3::X * (blocks.max.x - space.min.x),
        DVec3::X * (blocks.min.x - space.max.x),
        DVec3::Z * (blocks.max.z - space.min.z),
        DVec3::Z * (blocks.min.z - space.max.z),
    ]
    .map(|way| way + way.normalize_or_zero() * CLEARANCE);
    ways.sort_by(|a, b| a.length_squared().total_cmp(&b.length_squared()));
    let way = (ways.into_iter())
        .find(|way| way.length() <= REACH && !space.translated(*way).collides(solid));
    if let Some(way) = way {
        body.position += way;
        body.velocity = DVec3::ZERO;
    }
    way.is_some()
}

impl Aabb {
    /// The box around every block box this one overlaps.
    fn overlapped(&self, solid: &impl Solids) -> Option<Self> {
        let mut around: Option<Self> = None;
        self.each_box(solid, |block| {
            if self.meets(&block) {
                around = Some(around.map_or(block, |all| Self {
                    min: all.min.min(block.min),
                    max: all.max.max(block.max),
                }));
            }
            false
        });
        around
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn body_at(x: f64) -> Body {
        Body::at(DVec3::new(x, 64.0, 0.5))
    }

    #[test]
    fn a_block_put_on_a_body_pushes_it_aside_the_short_way() {
        let world = |x: i32, y: i32, z: i32| y < 64 || ((x, z) == (0, 0) && y < 66);
        let mut body = body_at(0.9);
        assert!(free_body(&mut body, &world));
        assert!((body.position.x - 1.3).abs() < 1e-3, "{}", body.position);
        assert!(!body.aabb().collides(&world));
        assert!(!free_body(&mut body, &world), "free: it stays there");
    }

    #[test]
    fn between_walls_it_climbs_on_the_block_and_buried_it_stays() {
        let pit = |x: i32, y: i32, z: i32| y < 65 || ((x, z) != (0, 0) && y < 70);
        let mut body = body_at(0.5);
        assert!(free_body(&mut body, &pit));
        assert!((body.position.y - 65.0).abs() < 1e-3);
        let mut buried = body_at(0.5);
        assert!(!free_body(&mut buried, &|_: i32, _: i32, _: i32| true));
        assert_eq!(buried.position, DVec3::new(0.5, 64.0, 0.5));
    }
}
