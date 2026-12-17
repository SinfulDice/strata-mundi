//! Laying out the starting camp of a new world, once, as its first player arrives: the
//! spot is planned from the generator alone (the same for a seed), then its blocks are
//! written into the saved columns, which the loader reads back like any changed column.

mod hint;
mod plan;

pub use plan::{CampPlan, Generated, plan};

use crate::game::{CampSite, Game};
use crate::rules::BlockRules;
use crate::save::{RegionStore, SavedCamp, WorldMeta};
use strata_core::camp::StartCamp;
use strata_core::coords::{BlockPos, SECTION_SIZE};
use strata_core::id::Identifier;
use strata_protocol::GameMode;
use strata_worldgen::Generator;

/// Looking a little down at the camp, toward the north (yaw, pitch in radians).
pub const WAKE_LOOK: [f32; 2] = [0.0, -0.35];

/// Whether a camp is laid out now: the world option is on, none was laid out yet, the
/// player is new, and the world starts in survival or adventure (a creative player
/// needs no supplies).
pub fn wanted(meta: &WorldMeta, new_player: bool) -> bool {
    let mode = matches!(meta.mode, GameMode::Survival | GameMode::Adventure);
    let laid = meta.camp_laid || meta.camp.is_some();
    meta.start_camp && !laid && new_player && mode
}

/// The camp planned near `spawn` (feet), recorded in `meta`, with the columns generated
/// for it. Where no spot will do, the player wakes at the spawn point with the camp's
/// supplies in their bag: a plan with no blocks.
pub fn found(
    meta: &mut WorldMeta,
    generator: &Generator,
    camp: &StartCamp,
    rules: &BlockRules,
    dimension: &Identifier,
) -> Option<(CampPlan, Generated)> {
    let [x, y, z] = meta.spawn?;
    let spawn = BlockPos::new(x.floor() as i32, y.floor() as i32, z.floor() as i32);
    meta.camp_laid = true;
    let Some((plan, columns)) = plan(generator, camp, spawn, rules) else {
        tracing::warn!("no dry ground for the starting camp: supplies given at the spawn");
        return Some((bare(generator, camp, spawn), Generated::new()));
    };
    tracing::info!(wake = ?plan.wake, "starting camp laid out");
    let at = |p: BlockPos| [p.x, p.y, p.z];
    meta.camp = Some(SavedCamp {
        dimension: dimension.clone(),
        tent: plan.tent.map(at),
        wake: at(plan.wake),
    });
    Some((plan, columns))
}

/// No camp: waking at the spawn point, the map still drawn from there.
fn bare(generator: &Generator, camp: &StartCamp, spawn: BlockPos) -> CampPlan {
    CampPlan {
        blocks: Vec::new(),
        wake: spawn,
        chest: None,
        tent: None,
        hint: hint::hint(generator, camp, spawn),
    }
}

/// Writes the plan's blocks into the saved columns (those generated while planning,
/// or read back if already saved).
pub fn build(plan: &CampPlan, mut columns: Generated, store: &mut RegionStore) {
    let mut touched = std::collections::HashSet::new();
    for &(pos, block) in &plan.blocks {
        let at = pos.column();
        if touched.insert(at)
            && let Some(saved) = store.load(at)
        {
            columns.insert(at, saved);
        }
        let Some(column) = columns.get_mut(&at) else {
            continue;
        };
        let (lx, lz) = (
            pos.x.rem_euclid(SECTION_SIZE),
            pos.z.rem_euclid(SECTION_SIZE),
        );
        column.set(lx as u32, pos.y, lz as u32, block);
    }
    for at in touched {
        if let Some(column) = columns.get(&at) {
            store.store(column);
        }
    }
}

/// The camp a save records, for the game.
pub fn site(saved: &SavedCamp) -> CampSite {
    let at = |[x, y, z]: [i32; 3]| BlockPos::new(x, y, z);
    CampSite {
        dimension: saved.dimension.clone(),
        tent: saved.tent.map(at),
        wake: at(saved.wake),
    }
}

/// The camp just laid out: its chest stocked (or the supplies given), the journal
/// begun, the player looking at it.
pub fn welcome(game: &mut Game, camp: &StartCamp, plan: &CampPlan) {
    game.stock_camp(camp, plan.chest, plan.hint);
    game.set_look(WAKE_LOOK);
}

#[cfg(test)]
#[allow(clippy::unwrap_used)]
mod tests;
