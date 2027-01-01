//! Creatures that swell until they burst (`bursts` in their species). Water, distance, a
//! hiding place or death let the air out; another blast nearby sets them off.

use super::Game;
use crate::ecs::Entity;
use crate::game::minds::ticks;
use crate::loader::ColumnLoader;
use glam::DVec3;
use strata_core::content::Bursts;
use strata_core::updates::BlockChange;
use strata_protocol::EntityAction;

/// Ticks between two hisses.
const HISS: u32 = 10;
/// It goes down so many times faster than it swells.
const SINKS: u32 = 2;
/// Sizes shown from flat to full.
const STEPS: f32 = 16.0;
/// How much farther a blow sends one full of air.
const LIGHT: f64 = 2.2;

/// How swollen one is; not kept in the save.
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct Fuse {
    /// Its mind holds its breath.
    pub held: bool,
    /// Set off by a blast: nothing but water stops it.
    pub lit: bool,
    wet: bool,
    ticks: u32,
    /// Added to its size, for the eyes only.
    pub grown: f32,
}

impl Fuse {
    pub fn is_swelling(&self) -> bool {
        self.ticks > 0
    }
}

impl Game {
    /// Its mind has it swell, or stop.
    pub(in crate::game) fn hold_breath(&mut self, entity: Entity, held: bool) {
        if let Some(mob) = self.ecs.mobs.get_mut(entity) {
            mob.fuse.held = held;
        }
    }

    pub(in crate::game) fn may_swell(&self, entity: Entity) -> bool {
        self.mob_def(entity).is_some_and(|def| def.bursts.is_some())
            && (self.ecs.mobs.get(entity)).is_some_and(|mob| !mob.fuse.wet)
    }

    /// Whether a blast makes it burst instead of harming it.
    pub(in crate::game) fn set_off(&mut self, entity: Entity) -> bool {
        let bursts = self.mob_def(entity).is_some_and(|def| def.bursts.is_some());
        if bursts && let Some(mob) = self.ecs.mobs.get_mut(entity) {
            mob.fuse.lit = true;
        }
        bursts
    }

    /// The blow sends it farther, full of air.
    pub(super) fn lightness(&self, entity: Entity) -> f64 {
        let swells = (self.ecs.mobs.get(entity)).is_some_and(|mob| mob.fuse.is_swelling());
        if swells { LIGHT } else { 1.0 }
    }

    pub(super) fn burst_tick(&mut self, loader: &mut ColumnLoader, changes: &mut Vec<BlockChange>) {
        let swelling: Vec<Entity> = (self.ecs.mobs.iter())
            .filter(|(_, mob)| mob.awake && (mob.fuse != Fuse::default()))
            .map(|(entity, _)| entity)
            .collect();
        for entity in swelling {
            let Some(bursts) = self.mob_def(entity).and_then(|def| def.bursts) else {
                continue;
            };
            let wet = self.surroundings(entity, loader).wet;
            if self.swell(entity, &bursts, wet) {
                self.burst(entity, &bursts, loader, changes);
            }
        }
    }

    /// Whether it is full.
    fn swell(&mut self, entity: Entity, bursts: &Bursts, wet: bool) -> bool {
        let full = ticks(bursts.fuse).max(1) as u32;
        let Some(mob) = self.ecs.mobs.get_mut(entity) else {
            return false;
        };
        let fuse = &mut mob.fuse;
        fuse.wet = wet;
        if wet {
            (fuse.held, fuse.lit) = (false, false);
        }
        let hisses = fuse.held || fuse.lit;
        if hisses {
            fuse.ticks += 1;
        } else {
            fuse.ticks = fuse.ticks.saturating_sub(SINKS);
        }
        let share = fuse.ticks as f32 / full as f32;
        fuse.grown = (share * STEPS).ceil() / STEPS * bursts.swells;
        let done = fuse.ticks >= full;
        if hisses && fuse.ticks % HISS == 1 {
            self.mob_acted(entity, EntityAction::Swell);
        }
        done
    }

    fn burst(
        &mut self,
        entity: Entity,
        bursts: &Bursts,
        loader: &mut ColumnLoader,
        changes: &mut Vec<BlockChange>,
    ) {
        let Some(body) = self.ecs.bodies.get(entity).copied() else {
            return;
        };
        let middle = body.position + DVec3::Y * (body.stature.height / 2.0);
        self.mob_acted(entity, EntityAction::Burst);
        let mut blast = bursts.blast;
        blast.damage *= self.strength_at_home(entity);
        let nature = self.nature_of(entity).cloned();
        self.remove_mob(entity);
        let hurt = self.explode(loader, (&blast, middle, Some(entity)), changes);
        for (victim, nature) in hurt.into_iter().zip(nature.iter().cycle()) {
            self.inflict(victim, &nature.inflicts, None);
        }
    }
}
