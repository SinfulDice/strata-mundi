//! Sleeping: lying down where it is safe, until someone comes near, a noise, a blow, too
//! much light or the end of its hours. Asleep, a creature thinks and perceives little.

use super::{Game, Me};
use crate::ecs::{Entity, Plan, Thoughts};
use crate::loader::ColumnLoader;
use strata_core::mind::{Mind, Sleep};
use strata_protocol::Posture;

/// Ticks between two looks at the light.
const LIGHT_EVERY: u64 = 40;

impl Game {
    pub(super) fn may_sleep(
        &self,
        me: &Me,
        mind: &Mind,
        thoughts: &Thoughts,
        sleep: &Sleep,
    ) -> bool {
        me.body.on_ground
            && me.peril.is_none()
            && !self.is_wronged(mind, thoughts)
            && (self.nearest(me, mind, thoughts, &sleep.wary))
                .is_none_or(|known| me.away_from(known.at) > sleep.within)
    }

    pub(super) fn sleep(
        &mut self,
        me: &Me,
        thoughts: &mut Thoughts,
        plan: &mut Plan,
        sleep: &Sleep,
        loader: &ColumnLoader,
    ) -> bool {
        if let Some(most) = sleep.light.filter(|_| self.tick >= plan.next) {
            plan.next = self.tick + LIGHT_EVERY;
            if self.light_on(me.entity, loader).0 > most {
                return true;
            }
        }
        thoughts.asleep = Some(sleep.senses);
        self.lie(me.entity, Some(Posture::Lying));
        false
    }

    pub(super) fn lie(&mut self, entity: Entity, posture: Option<Posture>) {
        if let Some(intent) = self.ecs.intents.get_mut(entity) {
            intent.rest = posture;
        }
    }
}
