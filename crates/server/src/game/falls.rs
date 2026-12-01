//! What structural integrity leaves to the game: the items of blocks taken away (a torch
//! on a falling block, a flower crushed under one), and whatever stood where a block
//! came to rest, lifted on top of it.

use super::Game;
use crate::loader::ColumnLoader;
use glam::DVec3;
use strata_core::coords::BlockPos;
use strata_core::physics::ItemBody;

impl Game {
    pub(super) fn settle_falls(&mut self, loader: &ColumnLoader) {
        for (pos, block) in self.updates.take_popped() {
            let loot = self.roll_loot_with(block, pos, None);
            self.spawn_loot(loot, pos);
        }
        for pos in self.updates.take_landed() {
            self.lift_out(loader, pos);
        }
    }

    /// Bodies, items, orbs and dummies inside the block at `pos` go up to the first
    /// free cell above it.
    fn lift_out(&mut self, loader: &ColumnLoader, pos: BlockPos) {
        let top = self.free_above(loader, pos);
        let cell = cell_box(pos);
        for (_, body) in self.ecs.bodies.iter_mut() {
            if body.aabb().overlaps(&cell) {
                body.position.y = body.position.y.max(top);
                body.velocity.y = body.velocity.y.max(0.0);
            }
        }
        let lift = |body: &mut ItemBody| {
            if inside(body.position, pos) {
                body.position.y = top;
                body.velocity.y = body.velocity.y.max(0.0);
            }
        };
        self.ecs
            .drops
            .iter_mut()
            .for_each(|(_, d)| lift(&mut d.body));
        self.ecs
            .orbs
            .iter_mut()
            .for_each(|(_, o)| lift(&mut o.body));
        self.ecs
            .dummies
            .iter_mut()
            .for_each(|(_, d)| lift(&mut d.body));
    }

    /// The bottom of the first non-solid cell above `pos`.
    fn free_above(&self, loader: &ColumnLoader, pos: BlockPos) -> f64 {
        let mut at = pos;
        while loader.block(at).is_some_and(|b| self.rules.is_solid(b)) {
            at = BlockPos::new(at.x, at.y + 1, at.z);
        }
        f64::from(at.y)
    }
}

fn cell_box(pos: BlockPos) -> strata_core::physics::Aabb {
    let min = DVec3::new(f64::from(pos.x), f64::from(pos.y), f64::from(pos.z));
    strata_core::physics::Aabb {
        min,
        max: min + 1.0,
    }
}

fn inside(position: DVec3, pos: BlockPos) -> bool {
    let floor = position.floor();
    (floor.x, floor.y, floor.z) == (f64::from(pos.x), f64::from(pos.y), f64::from(pos.z))
}
