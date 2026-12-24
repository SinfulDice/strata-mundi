//! A body caught inside a block (a door closed on it, sand settled there, a block put
//! down) goes to the nearest free place.

use super::{Aabb, Solids};
use crate::physics::Body;
use glam::DVec3;

/// Farthest a body is pushed out of a block, in blocks.
const REACH: f64 = 1.25;
const CLEARANCE: f64 = 1e-6;
/// Side of the middle of a body, at its feet, that no way out takes through a wall.
const CORE: f64 = 0.05;

/// Takes the body out of the blocks it overlaps, by the shortest way that crosses no wall;
/// `false` when it stays caught (or was free).
pub fn free_body(body: &mut Body, solid: &impl Solids) -> bool {
    let space = body.aabb();
    let mut blocks = Vec::new();
    space.each_box(solid, |block| {
        if space.meets(&block) {
            blocks.push(block);
        }
        false
    });
    if blocks.is_empty() {
        return false;
    }
    let sideways = |axis: usize| {
        let out = |block: &Aabb| {
            [
                block.max[axis] - space.min[axis] + CLEARANCE,
                block.min[axis] - space.max[axis] - CLEARANCE,
            ]
        };
        exits(blocks.iter().flat_map(out))
    };
    let up = exits((blocks.iter()).map(|block| block.max.y - space.min.y + CLEARANCE));
    let (east, south) = (sideways(0), sideways(2));
    let mut ways: Vec<DVec3> = (up.iter())
        .flat_map(|&y| east.iter().map(move |&x| (x, y)))
        .flat_map(|(x, y)| south.iter().map(move |&z| DVec3::new(x, y, z)))
        .filter(|way| way.length() <= REACH)
        .collect();
    ways.sort_by(|a, b| a.length_squared().total_cmp(&b.length_squared()));
    let core = Aabb::standing(body.position, CORE, body.stature.height.min(CORE));
    let way = (ways.into_iter())
        .find(|way| !space.translated(*way).collides(solid) && !crosses(core, *way, solid));
    if let Some(way) = way {
        body.position += way;
        body.velocity = DVec3::ZERO;
    }
    way.is_some()
}

/// Staying where it is along an axis, or leaving each block.
fn exits(ways: impl Iterator<Item = f64>) -> Vec<f64> {
    let mut exits: Vec<f64> = ways.filter(|way| way.abs() <= REACH).chain([0.0]).collect();
    exits.sort_by(f64::total_cmp);
    exits.dedup();
    exits
}

/// Whether the middle of a body, free where it is, would go through a block: up first,
/// then aside.
fn crosses(core: Aabb, way: DVec3, solid: &impl Solids) -> bool {
    let raised = core.translated(DVec3::Y * way.y);
    let end = core.translated(way);
    let swept = |from: Aabb, to: Aabb| Aabb {
        min: from.min.min(to.min),
        max: from.max.max(to.max),
    };
    !core.collides(solid)
        && (swept(core, raised).collides(solid) || swept(raised, end).collides(solid))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::physics::Stature;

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

    /// It grew in the corner of a room whose walls are one block thick.
    #[test]
    fn in_a_corner_it_leaves_both_walls_at_once_without_going_through_one() {
        let room = |x: i32, y: i32, z: i32| y < 64 || x == -1 || z == -1;
        let mut body = Body::of(
            Stature {
                width: 0.9,
                height: 1.4,
                eyes: 1.25,
            },
            DVec3::new(0.23, 64.0, 0.23),
        );
        assert!(free_body(&mut body, &room));
        let at = body.position;
        assert!(at.distance(DVec3::new(0.45, 64.0, 0.45)) < 1e-4, "{at}");
        assert!(!body.aabb().collides(&room));

        // Nowhere to go but behind the walls of a narrow way: it stays.
        let narrow = |x: i32, y: i32, _: i32| y < 64 || x == -1 || x == 1;
        body.stature.width = 1.2;
        body.position = DVec3::new(0.5, 64.0, 0.5);
        assert!(!free_body(&mut body, &narrow));
        assert_eq!(body.position, DVec3::new(0.5, 64.0, 0.5));
    }
}
