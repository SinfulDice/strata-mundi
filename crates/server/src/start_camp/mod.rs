//! Laying out the starting camp of a new world, once, as its first player arrives: the
//! spot is planned from the generator alone (the same for a seed), then its blocks are
//! written into the saved columns, which the loader reads back like any changed column.

mod plan;

pub use plan::{CampPlan, plan};

use crate::game::{CampSite, Game};
use crate::rules::BlockRules;
use crate::save::{RegionStore, SavedCamp, WorldMeta};
use std::collections::HashMap;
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
    meta.start_camp && meta.camp.is_none() && new_player && mode
}

/// The camp planned near `spawn` (feet), recorded in `meta`.
pub fn found(
    meta: &mut WorldMeta,
    generator: &Generator,
    camp: &StartCamp,
    rules: &BlockRules,
    dimension: &Identifier,
) -> Option<CampPlan> {
    let [x, y, z] = meta.spawn?;
    let spawn = BlockPos::new(x.floor() as i32, y.floor() as i32, z.floor() as i32);
    let plan = plan(generator, camp, spawn, rules);
    match &plan {
        Some(plan) => tracing::info!(wake = ?plan.wake, "starting camp laid out"),
        None => tracing::warn!("no flat dry ground for the starting camp near the spawn"),
    }
    let found = plan.as_ref()?;
    meta.camp = Some(SavedCamp {
        dimension: dimension.clone(),
        tent: found
            .tent
            .map_or([found.wake.x, found.wake.y, found.wake.z], |t| {
                [t.x, t.y, t.z]
            }),
        wake: [found.wake.x, found.wake.y, found.wake.z],
    });
    plan
}

/// Writes the plan's blocks into the saved columns (generated first if not saved yet).
pub fn build(plan: &CampPlan, generator: &Generator, store: &mut RegionStore) {
    let mut columns = HashMap::new();
    for &(pos, block) in &plan.blocks {
        let at = pos.column();
        let column = columns
            .entry(at)
            .or_insert_with(|| store.load(at).unwrap_or_else(|| generator.generate(at)));
        let (lx, lz) = (
            pos.x.rem_euclid(SECTION_SIZE),
            pos.z.rem_euclid(SECTION_SIZE),
        );
        column.set(lx as u32, pos.y, lz as u32, block);
    }
    for column in columns.values() {
        store.store(column);
    }
}

/// The camp a save records, for the game.
pub fn site(saved: &SavedCamp) -> CampSite {
    let at = |[x, y, z]: [i32; 3]| BlockPos::new(x, y, z);
    CampSite {
        dimension: saved.dimension.clone(),
        tent: at(saved.tent),
        wake: at(saved.wake),
    }
}

/// The camp just laid out: its chest stocked, the journal begun, the player looking at it.
pub fn welcome(game: &mut Game, camp: &StartCamp, plan: &CampPlan) {
    game.stock_camp(camp, plan.chest, plan.hint);
    game.set_look(WAKE_LOOK);
}

#[cfg(test)]
#[allow(clippy::unwrap_used)]
mod tests;
