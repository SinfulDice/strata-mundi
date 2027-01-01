//! A night of survival, or a while in a cave, to balance how many monsters come.

use super::player::Hands;
use super::{Armour, Arms, Gear, Lodging, Wilds};
use crate::ecs::Entity;
use crate::game::simulated::Harm;
use glam::DVec3;
use std::collections::{BTreeMap, HashMap};
use strata_core::content::{Content, EntityTypeId};
use strata_core::dimension::DimensionId;
use strata_core::sky::{DayCycle, Moment};

/// Ticks lived before, unhurt: by then the caves have the monsters of the day.
const BEFORE: u64 = 7200;
/// Ticks spent in a cave.
const SHIFT: u64 = 12_000;
const MINUTE: f32 = 1200.0;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Scene {
    pub armour: Armour,
    pub arms: Arms,
    pub lodging: Lodging,
    /// World option, in percent.
    pub danger: u16,
    /// The species of the companions that go along.
    pub team: &'static [&'static str],
    pub gear: Gear,
}

#[derive(Debug, Clone, Default)]
pub struct Outcome {
    /// Minutes until death, if it came.
    pub died: Option<f32>,
    /// Health lost, in points, and to whom.
    pub taken: f32,
    pub by: BTreeMap<String, f32>,
    pub kills: u64,
    /// Monsters killed near the player by others, and companions beaten.
    pub helped: u64,
    pub beaten: usize,
    /// The most monsters under the open sky at once, and how many on average there and
    /// under cover.
    pub most: usize,
    pub outside: f32,
    pub covered: f32,
}

impl Wilds {
    /// From sunset to sunrise, after the end of a day; in a cave, some minutes of a day.
    /// `None` where there is no cave.
    pub fn night(&mut self, content: &Content, scene: Scene) -> Option<Outcome> {
        self.game.set_wild_danger(scene.danger);
        // A place like any other, neither the spawn point nor a camp.
        self.game.set_spawn(DVec3::new(4000.0, 100.0, 0.0));
        self.equip(content, scene.armour, scene.arms);
        if !self.lodge(content, scene.lodging) {
            return None;
        }
        let terra = "strata:terra".parse().map(DimensionId);
        let cycle = terra.map_or_else(|_| DayCycle::default(), |terra| content.day_cycle(&terra));
        let (start, end) = match scene.lodging.is_a_cave() {
            true => {
                let noon = cycle.next(cycle.moment(Moment::Night), Moment::Day) + BEFORE;
                (noon, noon + SHIFT)
            }
            false => {
                let start = cycle.moment(Moment::Night);
                (start, cycle.next(start, Moment::Day))
            }
        };
        for time in start.saturating_sub(BEFORE)..start {
            self.game.set_daylight(cycle.daylight(time as f64));
            self.live();
        }
        // Those that gathered while nothing could hurt the player go away.
        self.clear();
        self.befriend(content, scene.team, scene.gear);
        let roams = scene.lodging == Lodging::Wild;
        // Each world has its own luck.
        let luck = start ^ self.seed.rotate_left(32);
        let mut hands = Hands::new(scene.arms, (roams, scene.lodging.is_a_cave()), luck);
        let mut outcome = Outcome::default();
        let before = self.told("mob_kills");
        let mut seconds = 0.0;
        for time in start..end {
            self.game.set_daylight(cycle.daylight(time as f64));
            self.act(&mut hands);
            self.suffer(content, &mut outcome);
            if time % 20 == 0 {
                let census = self.census();
                outcome.most = outcome.most.max(census.outside);
                outcome.outside += census.outside as f32;
                outcome.covered += (census.monsters - census.outside) as f32;
                seconds += 1.0;
            }
            if self.game.is_dead() || self.health() <= 0.0 {
                outcome.died = Some((time - start) as f32 / MINUTE);
                break;
            }
        }
        outcome.kills = self.told("mob_kills") - before;
        outcome.helped = outcome.helped.saturating_sub(outcome.kills);
        outcome.beaten = self.game.beaten_companions();
        outcome.outside /= f32::max(seconds, 1.0);
        outcome.covered /= f32::max(seconds, 1.0);
        Some(outcome)
    }

    /// One tick, and what it cost.
    fn suffer(&mut self, content: &Content, outcome: &mut Outcome) {
        let near: HashMap<Entity, EntityTypeId> = self.monsters_near().into_iter().collect();
        let (tick, before) = (self.game.tick, self.told("damage_taken"));
        self.game.tick(&mut self.loader);
        self.game.take_messages();
        let fell = |entity: &&Entity| self.game.ecs.mobs.get(**entity).is_none();
        outcome.helped += near.keys().filter(fell).count() as u64;
        // Kept in tenths of a point.
        let lost = (self.told("damage_taken") - before) as f32 / 10.0;
        if lost <= 0.0 {
            return;
        }
        outcome.taken += lost;
        let species = |entity: Entity| {
            let mob = self.game.ecs.mobs.get(entity).map(|mob| mob.kind);
            let id = content
                .entities
                .identifier(mob.or_else(|| near.get(&entity).copied())?)?;
            Some(id.name().to_owned())
        };
        let by = match self.game.harm_since(tick) {
            Harm::By(entity) => species(entity).unwrap_or_else(|| "?".to_owned()),
            Harm::Of(kind) => kind,
        };
        *outcome.by.entry(by).or_default() += lost;
    }
}
