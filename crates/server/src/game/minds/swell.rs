//! Taking root to swell near someone; what follows is in `mobs/burst`.

use super::{Game, Me};
use crate::ecs::{Known, Plan};
use crate::loader::ColumnLoader;

impl Game {
    /// Whether it gives up.
    pub(super) fn swell_at(
        &mut self,
        me: &Me,
        plan: &mut Plan,
        quarry: Option<Known>,
        loader: &ColumnLoader,
    ) -> bool {
        // A pane or a wall in between: never against a house whose people are safe inside.
        let quarry = quarry.filter(|known| self.nothing_stops(me, known.entity, loader));
        let Some(quarry) = quarry else {
            return true;
        };
        if plan.whom.is_none() {
            self.mob_stop(me.entity);
            plan.whom = Some(quarry.entity);
        }
        let look = self.towards(me, &quarry);
        self.look_at(me.entity, look);
        self.hold_breath(me.entity, true);
        false
    }
}
