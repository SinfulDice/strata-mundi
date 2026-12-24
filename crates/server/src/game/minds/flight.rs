//! Running from someone, or from what burns or drowns.

use super::{Game, Me};
use crate::ecs::{Aim, Known, Peril, Plan, Travel};
use crate::game::terrain::WorldTerrain;
use crate::loader::ColumnLoader;
use glam::DVec3;
use strata_core::content::Breathes;
use strata_core::coords::BlockPos;
use strata_core::path::Grid;

/// How far around it a safe place is looked for, in blocks, and how often, in ticks.
const AROUND: i32 = 7;
const LEVELS: i32 = 4;
const LOOKS_EVERY: u64 = 20;
/// Without one, it runs this far from where it is.
const ANYWHERE: f64 = 8.0;

impl Game {
    pub(super) fn flee(
        &mut self,
        me: &Me,
        known: Option<Known>,
        (distance, run): (f64, bool),
    ) -> bool {
        let Some(known) = known else {
            return true;
        };
        let aim = Aim::Away {
            from: known.at,
            distance,
        };
        self.mob_go(me.entity, aim, run);
        false
    }

    pub(super) fn escape(&mut self, me: &Me, plan: &mut Plan, loader: &ColumnLoader) -> bool {
        let Some(peril) = me.peril else {
            return true;
        };
        if self.tick >= plan.next {
            plan.next = self.tick + LOOKS_EVERY;
            plan.place = self.refuge(me, peril, loader);
        }
        let aim = match plan.place {
            Some(at) => Aim::Place { at, within: 0.4 },
            None => Aim::Away {
                from: me.body.position,
                distance: ANYWHERE,
            },
        };
        // Always from where it was, or it would never get away.
        if plan.place.is_some() || self.mob_travel(me.entity) == Travel::Idle {
            self.mob_go(me.entity, aim, true);
        }
        false
    }

    /// The nearest place without this peril.
    fn refuge(&self, me: &Me, peril: Peril, loader: &ColumnLoader) -> Option<DVec3> {
        let terrain = WorldTerrain::new(loader, &self.rules, self.border);
        let breathes = self.mob_def(me.entity)?.breathes;
        let head = me.body.stature.height.ceil() as i32 - 1;
        let feet = me.body.position.floor().as_ivec3();
        let safe = |pos: &BlockPos| {
            let block = |up: i32| terrain.block(pos.x, pos.y + up, pos.z);
            let room = (0..=head).all(|up| block(up).shape.is_empty() && !block(up).harm);
            let wet = |up: i32| block(up).liquid > 0;
            let stands = !block(-1).shape.is_empty() && !block(-1).harm;
            let beside = || {
                let sides = [(1, 0), (-1, 0), (0, 1), (0, -1)];
                (sides.iter()).all(|(x, z)| !terrain.block(pos.x + x, pos.y, pos.z + z).harm)
            };
            room && match peril {
                Peril::Burnt => (stands || wet(0)) && beside(),
                Peril::OnFire => wet(0),
                Peril::Breathless if breathes == Breathes::Water => wet(0),
                Peril::Breathless => stands && !wet(head),
            }
        };
        let cells = (-AROUND..=AROUND).flat_map(|x| {
            (-LEVELS..=LEVELS).flat_map(move |y| {
                (-AROUND..=AROUND).map(move |z| BlockPos::new(feet.x + x, feet.y + y, feet.z + z))
            })
        });
        let place = |pos: BlockPos| {
            DVec3::new(
                f64::from(pos.x) + 0.5,
                f64::from(pos.y),
                f64::from(pos.z) + 0.5,
            )
        };
        let mut nearest: Option<(f64, DVec3)> = None;
        for pos in cells {
            let away = me.away_from(place(pos));
            if nearest.is_none_or(|(best, _)| away < best) && safe(&pos) {
                nearest = Some((away, place(pos)));
            }
        }
        nearest.map(|(_, place)| place)
    }
}
