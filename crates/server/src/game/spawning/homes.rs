//! Where people live: the lights and the buildings of the land someone changed, kept by
//! section so that asking how calm a place is costs a few additions.
//!
//! Land is read again after a change, a few columns in a tick. Villages, built by the world
//! and not by a player, will only have to ask for theirs (`Homes::look_at`).

use super::Game;
use crate::loader::ColumnLoader;
use glam::DVec3;
use std::collections::{BTreeSet, HashMap};
use std::ops::Bound::{Excluded, Unbounded};
use strata_core::chunk::Column;
use strata_core::coords::{ColumnPos, SECTION_SIZE};
use strata_core::spawning::Refuge;

/// Columns read in a tick.
const PER_TICK: usize = 2;
/// With more columns kept, those not loaded are forgotten.
const KEPT: usize = 1024;

#[derive(Debug, Default)]
pub(super) struct Homes {
    /// The weight of the signs in each section that has some, by its height.
    signs: HashMap<ColumnPos, Vec<(i32, f32)>>,
    /// To read, by x and z, and the last one read: each has its turn, in the same order in
    /// the same world.
    stale: BTreeSet<(i32, i32)>,
    last: (i32, i32),
}

impl Homes {
    /// The column will be read soon.
    pub fn look_at(&mut self, pos: ColumnPos) {
        self.stale.insert((pos.x, pos.z));
    }

    fn read(&mut self, loader: &ColumnLoader, refuge: &Refuge) {
        for _ in 0..PER_TICK {
            let after = (Excluded(self.last), Unbounded);
            let next = self
                .stale
                .range(after)
                .next()
                .or_else(|| self.stale.first());
            let Some(&(x, z)) = next else {
                break;
            };
            self.stale.remove(&(x, z));
            self.last = (x, z);
            let pos = ColumnPos { x, z };
            let signs = loader.column(pos).map(|column| signs_of(column, refuge));
            match signs.filter(|signs| !signs.is_empty()) {
                Some(signs) => self.signs.insert(pos, signs),
                None => self.signs.remove(&pos),
            };
        }
        if self.signs.len() > KEPT {
            self.signs.retain(|pos, _| loader.column(*pos).is_some());
        }
    }

    /// How calm a place is, 0 to 1.
    fn calm(&self, at: DVec3, refuge: &Refuge) -> f32 {
        if self.signs.is_empty() {
            return 0.0;
        }
        let side = f64::from(SECTION_SIZE);
        let reach = f64::from(refuge.reach);
        let along = |from: f64| {
            let column = |at: f64| (at / side).floor() as i32;
            column(from - reach)..=column(from + reach)
        };
        let columns = along(at.x).flat_map(|x| along(at.z).map(move |z| ColumnPos { x, z }));
        let signs = columns.filter_map(|pos| Some((pos, self.signs.get(&pos)?)));
        refuge.calm(signs.flat_map(|(pos, sections)| {
            sections.iter().map(move |&(y, weight)| {
                let low = DVec3::new(pos.x.into(), y.into(), pos.z.into()) * side;
                let away = at.distance(at.clamp(low, low + DVec3::splat(side)));
                (weight, away as f32)
            })
        }))
    }
}

fn signs_of(column: &Column, refuge: &Refuge) -> Vec<(i32, f32)> {
    let mut signs = Vec::new();
    for (y, section) in column.sections().iter().enumerate() {
        let any = |&block: &_| refuge.weight(block) > 0.0;
        if section.is_empty() || !section.palette().iter().any(any) {
            continue;
        }
        let side = 0..SECTION_SIZE as u32;
        let cells = side.clone().flat_map(|x| {
            let side = side.clone();
            (side.clone()).flat_map(move |y| side.clone().map(move |z| (x, y, z)))
        });
        let weight: f32 = cells
            .map(|(x, y, z)| refuge.weight(section.get(x, y, z)))
            .sum();
        if weight > 0.0 {
            // More would not make it calmer, nor reach farther.
            signs.push((y as i32, weight.min(refuge.enough)));
        }
    }
    signs
}

impl Game {
    pub(super) fn homes_tick(&mut self, loader: &mut ColumnLoader) {
        let homes = &mut self.population.homes;
        loader.take_touched().for_each(|pos| homes.look_at(pos));
        homes.read(loader, &self.rules.spawning.refuge);
    }

    /// World option: how much more dangerous the wild is, in percent.
    pub fn set_wild_danger(&mut self, percent: u16) {
        self.population.danger = f32::from(percent.min(strata_protocol::MAX_WILD_DANGER)) / 100.0;
    }

    /// The share of what a category allows far from everything that a place gets; over 1
    /// when the world wants more.
    pub(super) fn wild_share(&self, category: usize, at: DVec3) -> f32 {
        let spawning = &self.rules.spawning;
        let wild = spawning
            .category(category)
            .and_then(|category| category.wild);
        wild.map_or(1.0, |wild| {
            let calm = self.population.homes.calm(at, &spawning.refuge);
            wild.share(calm, self.population.danger)
        })
    }

    /// The share there is where nobody lives.
    pub(super) fn wildest_share(&self, category: usize) -> f32 {
        let wild = (self.rules.spawning.category(category)).and_then(|category| category.wild);
        wild.map_or(1.0, |wild| wild.share(0.0, self.population.danger))
    }
}

#[cfg(test)]
impl Game {
    pub(crate) fn calm_here(&self) -> f32 {
        let here = self.player_body().map_or(DVec3::ZERO, |body| body.position);
        (self.population.homes).calm(here, &self.rules.spawning.refuge)
    }

    pub(crate) fn forget_homes(&mut self) {
        self.population.homes = Homes::default();
    }
}
