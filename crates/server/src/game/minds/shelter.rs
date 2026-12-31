//! Getting out from under the open sky. The places around are looked at from the nearest
//! on, a few at each thought and a limited number in a tick, all creatures together.

use super::{Game, Me};
use crate::ecs::{Aim, Search, Sky, Thoughts, Travel};
use crate::loader::ColumnLoader;
use glam::DVec3;
use std::sync::LazyLock;
use strata_core::content::BlockId;
use strata_core::coords::{BlockPos, SECTION_SIZE};
use strata_core::mind::{Brick, Mind, Seconds};

/// Places looked at in a thought, and in a tick.
const PER_THOUGHT: u32 = 16;
pub(super) const PER_TICK: u32 = 64;
/// Seconds before it looks again where there was none.
const AGAIN: Seconds = (20.0, 40.0);
/// Ticks before it looks at the sky above the same place again.
const SKY_EVERY: u64 = 20;
/// Farthest place looked at (`Shelter` allows no more), in blocks.
const FARTHEST: i32 = 32;
/// Room it wants from who is already there, in blocks.
const ROOM: f64 = 0.8;
/// And from a place it could not get to.
const ELSEWHERE: f64 = 4.0;

/// Every place around, the nearest first.
static AROUND: LazyLock<Vec<(i32, i32)>> = LazyLock::new(|| {
    let side = -FARTHEST..=FARTHEST;
    let mut all: Vec<(i32, i32)> = (side.clone())
        .flat_map(|x| side.clone().map(move |z| (x, z)))
        .filter(|(x, z)| x * x + z * z <= FARTHEST * FARTHEST)
        .collect();
    all.sort_by_key(|&(x, z)| (x * x + z * z, x, z));
    all
});

impl Game {
    /// Keeps `thoughts.exposed` right while one of its behaviours fears the open sky.
    /// Under it, a shelter is looked for.
    pub(super) fn feel_the_sky(
        &mut self,
        me: &Me,
        mind: &Mind,
        thoughts: &mut Thoughts,
        loader: &ColumnLoader,
    ) {
        let hides = (mind.behaviors.iter()).find_map(|(_, behavior)| match behavior.does {
            Brick::Shelter { range, .. } => {
                (self.allows(me, mind, thoughts, behavior)).then_some(range)
            }
            _ => None,
        });
        let Some(range) = hides else {
            (thoughts.exposed, thoughts.search) = (None, Search::default());
            return;
        };
        let cell = me.body.position.floor();
        let known = (thoughts.exposed)
            .filter(|sky| sky.cell == cell && self.tick.saturating_sub(sky.tick) < SKY_EVERY);
        if known.is_none() {
            thoughts.exposed = Some(Sky {
                cell,
                tick: self.tick,
                open: !self.is_covered(cell, loader),
            });
        }
        if thoughts.exposed.is_some_and(|sky| sky.open) {
            self.seek_shelter(me, &mut thoughts.search, range, loader);
        } else {
            thoughts.search = Search::default();
        }
    }

    /// Whether something above a place hides it from the sky. Rain (v0.5) can ask the same.
    pub(in crate::game) fn is_covered(&self, at: DVec3, loader: &ColumnLoader) -> bool {
        let cell = at.floor().as_ivec3();
        let pos = BlockPos::new(cell.x, cell.y, cell.z);
        let Some(column) = loader.column(pos.column()) else {
            return false;
        };
        let (x, z) = (
            cell.x.rem_euclid(SECTION_SIZE) as u32,
            cell.z.rem_euclid(SECTION_SIZE) as u32,
        );
        let hides = |block: BlockId| block != BlockId::AIR && !self.rules.screen(block).is_empty();
        (column.sections().iter().zip(0_i32..))
            .filter(|(section, index)| {
                (index + 1) * SECTION_SIZE > cell.y + 1 && !section.is_empty()
            })
            .any(|(_, index)| {
                let bottom = index * SECTION_SIZE;
                (bottom.max(cell.y + 1)..bottom + SECTION_SIZE).any(|y| hides(column.get(x, y, z)))
            })
    }

    /// Looks at a few more places, whatever it is doing.
    fn seek_shelter(&mut self, me: &Me, search: &mut Search, range: f64, loader: &ColumnLoader) {
        if search.found.is_some() || self.tick < search.next {
            return;
        }
        let from = *(search.from).get_or_insert(me.body.position);
        for _ in 0..PER_THOUGHT {
            if !self.searches.shelter(me.entity) {
                return;
            }
            let next = AROUND.get(search.count).copied();
            let Some((x, z)) = next.filter(|(x, z)| f64::from(x * x + z * z) <= range * range)
            else {
                let next = self.tick + self.draw(me.entity, 6, AGAIN);
                *search = Search {
                    next,
                    ..Search::default()
                };
                return;
            };
            search.count += 1;
            let beside = from + DVec3::new(x.into(), 0.0, z.into());
            let avoided = |failed: DVec3| (beside - failed).with_y(0.0).length() < ELSEWHERE;
            if search.avoid.is_some_and(avoided) {
                continue;
            }
            search.found = (self.place_near(me, beside, loader))
                .filter(|&at| self.is_covered(at, loader) && !self.is_taken(me, at));
            if search.found.is_some() {
                return;
            }
        }
    }

    /// Goes where it found a shelter; it no longer makes sense once under cover.
    pub(super) fn take_shelter(&mut self, me: &Me, thoughts: &mut Thoughts, run: bool) -> bool {
        let Some(at) = thoughts.search.found else {
            return true;
        };
        self.mob_go(me.entity, Aim::Place { at, within: 0.4 }, run);
        let travel = self.mob_travel(me.entity);
        let over = !matches!(travel, Travel::Searching | Travel::Going);
        if over {
            // Someone took it, or there is no way: another, elsewhere.
            (thoughts.search.found, thoughts.search.avoid) = (None, Some(at));
        }
        over
    }

    fn is_taken(&self, me: &Me, at: DVec3) -> bool {
        (self.ecs.mobs.iter()).any(|(entity, _)| {
            let body = self.ecs.bodies.get(entity);
            entity != me.entity && body.is_some_and(|body| body.position.distance(at) < ROOM)
        })
    }
}
