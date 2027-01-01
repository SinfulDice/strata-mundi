//! What structural integrity leaves to the game: the items of blocks taken away (a torch
//! on a falling block, a flower crushed under one), and whatever stood where a block
//! came to rest, lifted on top of it.

use super::Game;
use crate::loader::ColumnLoader;
use glam::DVec3;
use strata_core::content::Face;
use strata_core::coords::BlockPos;
use strata_core::physics::ItemBody;

impl Game {
    pub(super) fn settle_falls(&mut self, loader: &ColumnLoader) {
        self.settle_popped(false);
        for pos in self.updates.take_landed() {
            self.lift_out(loader, pos);
        }
    }

    /// What lost its support leaves its item; `blown`, as if the right tool had taken it.
    pub(super) fn settle_popped(&mut self, blown: bool) {
        // Several cells of one painting may go in a tick: it is one item.
        let mut paintings = Vec::new();
        for (pos, block) in self.updates.take_popped() {
            if let Some(whole) = self.whole_painting(pos, block) {
                if paintings.contains(&whole) {
                    continue;
                }
                paintings.push(whole);
            }
            let loot = match blown {
                true => self.blown_loot(block, pos),
                false => self.roll_loot_with(block, pos, None),
            };
            self.keep_layers(block, pos, &loot);
            self.spawn_loot(loot, pos);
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

    /// The top of the solid blocks piled from `pos` up.
    pub(super) fn free_above(&self, loader: &ColumnLoader, pos: BlockPos) -> f64 {
        let (mut at, mut top) = (pos, f64::from(pos.y));
        while let Some(shape) =
            (loader.block(at).map(|b| self.rules.shape(b))).filter(|shape| !shape.is_empty())
        {
            let height = shape.barrier().map(|b| b.bounds().1[1]);
            top = top.max(f64::from(at.y) + height.fold(0.0, f64::max));
            at = at.neighbour(Face::Up);
        }
        top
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
