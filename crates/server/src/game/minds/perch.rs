//! Flyers coming down to rest.

use super::{Game, Me};
use crate::ecs::MoveIntent;
use crate::loader::ColumnLoader;
use strata_core::path::Grid;

/// How far under it the ground is looked for, in blocks, and the share of its speed it comes
/// down at.
const DOWN: i32 = 24;
const GENTLY: f32 = 0.4;

impl Game {
    /// Down to what is under it, if one may land there; it hovers otherwise.
    pub(super) fn come_down(&mut self, me: &Me, loader: &ColumnLoader) {
        if !me.body.flying {
            return;
        }
        let terrain = self.terrain(loader);
        let feet = me.body.position.floor().as_ivec3();
        let below = (0..=DOWN)
            .map(|down| terrain.block(feet.x, feet.y - down, feet.z))
            .find(|block| block.liquid > 0 || block.harm || !block.shape.is_empty());
        let lands = below.is_some_and(|block| block.liquid == 0 && !block.harm);
        let rise = if lands { -GENTLY } else { 0.0 };
        self.steer(
            me.entity,
            MoveIntent {
                rise,
                ..MoveIntent::default()
            },
        );
    }
}
