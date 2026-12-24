//! Placing blocks: where a block goes, which way it turns, and who stands in the way.

use super::Game;
use crate::loader::{Bounded, ColumnLoader};
use strata_core::content::{BlockId, Face, Facing};
use strata_core::coords::BlockPos;
use strata_core::raycast::RayHit;
use strata_core::updates::{BlockChange, Laying, cell};

impl Game {
    /// Validated placement into a free cell (`gives_way`) that no player stands in: next to
    /// a solid block, or in place of a replaceable one (plants). Turned blocks (logs)
    /// follow the clicked face, attached ones (torches) lean on the clicked block; plants
    /// and torches need their support. A bed puts its head down behind its foot, a door
    /// its upper half on the lower one. A slab against half of its like, or in its cell,
    /// makes it whole.
    pub fn place_block(
        &mut self,
        loader: &mut ColumnLoader,
        hit: RayHit,
        block: BlockId,
    ) -> Vec<BlockChange> {
        let RayHit {
            block: against,
            face,
            ..
        } = hit;
        let completed = (against.is_valid(self.border))
            .then(|| (self.rules.updates()).completed_slab(block, hit, |pos| loader.block(pos)))
            .flatten();
        let extended = self.rope_end(loader, against, block);
        let target = (completed.map(|(pos, _)| pos))
            .or(extended)
            .or_else(|| self.placement_target(loader, against, face));
        let Some(target) = target else {
            return Vec::new();
        };
        let reached = if extended.is_some() { against } else { target };
        let world = Bounded {
            loader,
            border: self.border,
        };
        let laying = Laying::new(hit, self.look()[0]);
        let variant = match completed {
            Some((_, double)) => Some(double),
            None => (self.rules.updates())
                .placed_variant(block, laying, |side| cell(&world, target.neighbour(side)))
                .map(|variant| self.facing_player(variant)),
        };
        let bag = self.holds_bag_of(block);
        let held = self
            .held_item()
            .is_some_and(|item| self.rules.block_item(block) == Some(item));
        let head = variant.and_then(|variant| self.second_half(loader, target, variant));
        let allowed = ((self.rules.is_placeable(block) && held) || bag)
            && self.may_place(block)
            && self.in_reach(reached)
            && !variant.is_some_and(|variant| self.blocks_a_player(target, variant))
            && head.is_some()
            && self.may_unroll_at(loader, target, block)
            && self.take_action();
        let mut changes = Vec::new();
        if let (true, Some(variant)) = (allowed, variant) {
            self.set_block(loader, target, variant, &mut changes);
            self.count_block("placed", variant);
            self.block_noise(strata_core::mind::Noise::Place, target);
            if let Some(item) = self.rules.block_item(variant) {
                self.progress(strata_core::advancement::Event::Placed(item));
            }
            if let Some((pos, half)) = head.flatten() {
                self.set_block(loader, pos, half, &mut changes);
            }
            let layers = self.held_layers();
            if bag {
                self.put_down_bag(target);
            } else {
                self.consume_held();
            }
            self.unroll(loader, target, variant, &mut changes);
            self.write_new_sign(target, variant);
            self.hang_layers(loader, target, variant, &layers);
        }
        changes
    }

    /// The cell a block placed against `against` goes to, if any.
    pub(super) fn placement_target(
        &self,
        loader: &ColumnLoader,
        against: BlockPos,
        face: Face,
    ) -> Option<BlockPos> {
        if !against.is_valid(self.border) {
            return None;
        }
        let aimed = loader.block(against)?;
        if self.rules.is_replaceable(aimed) {
            return Some(against);
        }
        let target = against.neighbour(face);
        let gives_way = self.gives_way(loader.block(target)?);
        (self.rules.is_solid(aimed) && gives_way && target.is_valid(self.border)).then_some(target)
    }

    /// Air, liquids, fire and the plants made for it: anything else (a torch, a lantern)
    /// would vanish without its item.
    fn gives_way(&self, block: BlockId) -> bool {
        block == BlockId::AIR
            || self.rules.is_replaceable(block)
            || self.rules.liquid(block).is_some()
            || self.rules.updates().fire(block).is_some()
    }

    /// A block with a front (furnace) turns it toward the player placing it.
    fn facing_player(&self, block: BlockId) -> BlockId {
        let Some(facing) = self.rules.facing(block) else {
            return block;
        };
        facing.variant(Facing::front_toward_viewer(self.look()[0]), false)
    }

    pub(super) fn blocks_a_player(&self, pos: BlockPos, block: BlockId) -> bool {
        let shape = self.rules.shape(block);
        (self.ecs.bodies.iter()).any(|(_, body)| body.aabb().overlaps_shape(pos, shape))
    }
}
