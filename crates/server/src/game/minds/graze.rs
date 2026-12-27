//! Eating the blocks beside it.

use super::{Game, Me, ticks};
use crate::ecs::{Entity, Plan};
use crate::loader::ColumnLoader;
use glam::DVec3;
use std::collections::BTreeMap;
use strata_core::content::BlockId;
use strata_core::coords::BlockPos;
use strata_core::mind::look_angles;
use strata_core::updates::BlockChange;
use strata_protocol::EntityAction;

/// A block to become another, if it is still what was eaten.
#[derive(Debug, Clone, Copy)]
pub struct Bite {
    pub by: Entity,
    pub pos: BlockPos,
    pub eaten: BlockId,
    pub left: BlockId,
}

impl Game {
    pub(super) fn graze(
        &mut self,
        me: &Me,
        plan: &mut Plan,
        (menu, lasts): (&BTreeMap<BlockId, BlockId>, f32),
        loader: &ColumnLoader,
    ) -> bool {
        let Some(bite) = plan.bite else {
            plan.bite = self.meal(me, menu, loader);
            plan.until = Some(self.tick + ticks(lasts));
            return plan.bite.is_none();
        };
        let [x, y, z] = [bite.pos.x, bite.pos.y, bite.pos.z].map(f64::from);
        let there = DVec3::new(x + 0.5, y + 0.5, z + 0.5);
        self.look_at(me.entity, Some(look_angles(there - me.body.eyes())));
        let over = plan.until.is_none_or(|until| self.tick >= until);
        if over {
            self.pasture.bites.push(bite);
        }
        over
    }

    /// Before it first, then around; what grows on the ground before the ground.
    fn meal(
        &self,
        me: &Me,
        menu: &BTreeMap<BlockId, BlockId>,
        loader: &ColumnLoader,
    ) -> Option<Bite> {
        let feet = me.body.position.floor().as_ivec3();
        let (sin, cos) = me.look[0].sin_cos();
        let ahead = (sin.round() as i32, -cos.round() as i32);
        let sides = [(1, 0), (0, 1), (-1, 0), (0, -1), (0, 0)];
        [0, -1].into_iter().find_map(|up| {
            [ahead].into_iter().chain(sides).find_map(|(x, z)| {
                let pos = BlockPos::new(feet.x + x, feet.y + up, feet.z + z);
                let eaten = loader.block(pos)?;
                let above = loader.block(BlockPos {
                    y: pos.y + 1,
                    ..pos
                })?;
                let left = *menu.get(&eaten)?;
                self.rules.shape(above).is_empty().then_some(Bite {
                    by: me.entity,
                    pos,
                    eaten,
                    left,
                })
            })
        })
    }

    /// Grass makes wool, even where the world does not let it be eaten away.
    fn regrow_coat(&mut self, entity: Entity) {
        if let Some(mob) = self.ecs.mobs.get_mut(entity) {
            mob.rearing.shorn = false;
        }
        self.mob_acted(entity, EntityAction::Eat);
    }

    /// What was eaten since the last tick is gone, if the world allows it.
    pub(in crate::game) fn bites_tick(
        &mut self,
        loader: &mut ColumnLoader,
        changes: &mut Vec<BlockChange>,
    ) {
        for bite in std::mem::take(&mut self.pasture.bites) {
            if loader.block(bite.pos) != Some(bite.eaten) {
                continue;
            }
            self.regrow_coat(bite.by);
            if self.creatures_change_blocks {
                self.set_block(loader, bite.pos, bite.left, changes);
            }
        }
    }
}
