//! Companions with no entity: lost on the way, sent home, or beaten. They wait in the
//! save of their owner, whole, and come back beside them at a safe place, never while
//! anyone fights.

use super::{Game, Order, SECOND};
use crate::ecs::Entity;
use crate::game::spawning::is_free;
use crate::game::terrain::WorldTerrain;
use crate::loader::ColumnLoader;
use crate::save::SavedMob;
use glam::DVec3;
use serde::{Deserialize, Serialize};
use strata_core::content::Movement;
use strata_core::physics::{Aabb, Body, TICK};
use strata_core::spawning::Habitat;
use strata_core::survival::engine;

/// Blocks from its owner beyond which it is apart, and seconds before it is lost so: no way
/// leads to them.
const APART: f64 = 10.0;
const PATIENCE: u8 = 10;
/// Places tried around the owner, and how far.
const SPOTS: u32 = 12;
const RING: (f64, f64) = (2.0, 4.0);

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum Absence {
    /// It comes back as soon as it can.
    Lost,
    PutAway,
    /// So many ticks left; then it comes as soon as there is room for it.
    Resting(u32),
}

#[derive(Debug, Clone, PartialEq)]
pub struct Away {
    pub id: u32,
    pub mob: SavedMob,
    /// Its health when whole.
    pub most: f32,
    pub absence: Absence,
}

impl Game {
    fn send_away(&mut self, entity: Entity, absence: Absence) -> bool {
        self.throw_rider(entity);
        self.part_with_leash(entity);
        self.drop_leash(entity);
        let Some((_, mob)) = self.saved_mob(entity) else {
            return false;
        };
        let most = (self.ecs.healths.get(entity)).map_or(1.0, |health| health.max);
        // It leaves with its harness: nothing of it falls.
        if let Some(mob) = self.ecs.mobs.get_mut(entity) {
            mob.tack = Default::default();
        }
        self.add_away(mob, most, absence);
        self.remove_mob(entity);
        true
    }

    /// Those that rest from a fight.
    #[cfg(feature = "bench")]
    pub(crate) fn beaten_companions(&self) -> usize {
        let away = self.companions.away.iter();
        away.filter(|one| matches!(one.absence, Absence::Resting(_)))
            .count()
    }

    fn add_away(&mut self, mut mob: SavedMob, most: f32, absence: Absence) {
        // It comes back ready to go along.
        mob.data.0.remove(&engine("order"));
        mob.velocity = [0.0; 3];
        let id = self.companions.next_id;
        self.companions.next_id += 1;
        self.companions.away.push(Away {
            id,
            mob,
            most,
            absence,
        });
    }

    /// Its column goes away: one that goes along follows its owner, and does not stay
    /// behind in the save of the land.
    pub(in crate::game) fn leave_for_owner(&mut self, entity: Entity) -> bool {
        let goes = self.is_attached(entity)
            && self.order_of(entity) != Order::Stay
            && self.tether(entity).is_none();
        goes && self.send_away(entity, Absence::Lost)
    }

    /// Beaten, it slips away to rest, unless the world lets companions die. Whether it did.
    pub(in crate::game) fn faints(&mut self, entity: Entity) -> bool {
        if !self.companions.rest || !self.is_attached(entity) {
            return false;
        }
        let species = self.species_key(entity);
        let rest = (f64::from(self.rules.companions.rest) / TICK) as u32;
        if !self.send_away(entity, Absence::Resting(rest)) {
            return false;
        }
        if let Some(one) = self.companions.away.last_mut() {
            one.mob.effects = Default::default();
            one.mob.breathless = 0;
            // Bounded by its own when it wakes.
            one.mob.health = f32::MAX;
        }
        self.tell_player(false, "companion-beaten", &[("species", species)]);
        true
    }

    pub(super) fn is_young_away(&self, one: &Away) -> bool {
        one.mob.data.0.contains_key(&engine("grown_at"))
    }

    pub(super) fn rest_away(&mut self) {
        for one in &mut self.companions.away {
            if let Absence::Resting(left) = &mut one.absence {
                *left = left.saturating_sub(SECOND as u32);
            }
        }
    }

    /// Sends one home, out of any fight.
    pub(super) fn put_away(&mut self, entity: Entity) {
        if !self.hears(entity) || !self.may_whistle() {
            return;
        }
        self.send_away(entity, Absence::PutAway);
    }

    pub(super) fn call_back(&mut self, id: u32) {
        let place = self.companions.away.iter().position(|one| one.id == id);
        let Some(place) = place.filter(|_| self.may_whistle()) else {
            return;
        };
        let rests =
            matches!(self.companions.away[place].absence, Absence::Resting(left) if left > 0);
        if rests {
            return self.tell_player(false, "companion-rests", &[]);
        }
        if !self.has_room_for_one() {
            return self.tell_limit("companion-limit");
        }
        self.companions.away[place].absence = Absence::Lost;
    }

    fn may_whistle(&mut self) -> bool {
        if !self.carries_whistle() {
            self.tell_player(false, "companion-no-whistle", &[]);
            return false;
        }
        if !self.is_calm() {
            self.tell_player(false, "companion-fighting", &[]);
            return false;
        }
        true
    }

    /// One at a time comes back beside its owner, when they are at peace, awake and on the
    /// ground.
    pub(super) fn bring_back(&mut self, loader: &ColumnLoader) {
        let ready = self.is_calm()
            && self.owner_place().is_some()
            && !self.is_riding()
            && self.player_body().is_some_and(|body| body.on_ground)
            && (self.ecs.controls.get(self.player)).is_some_and(|c| c.sleeping.is_none());
        self.lose_far_ones(ready);
        if !ready {
            return;
        }
        let room = self.has_room_for_one();
        let next = self.companions.away.iter().position(|one| {
            let due = match one.absence {
                Absence::Lost => true,
                Absence::Resting(left) => left == 0 && room,
                Absence::PutAway => false,
            };
            due && self.rules.entities.key(&one.mob.kind).is_some()
        });
        let Some(next) = next else {
            return;
        };
        let Some(at) = self.spot_for(&self.companions.away[next].mob, loader) else {
            // Another may fit where this one does not.
            return self.companions.away.rotate_left(1);
        };
        let one = self.companions.away.remove(next);
        let mob = SavedMob {
            position: at.to_array(),
            ..one.mob.clone()
        };
        match self.wake_mob(&mob) {
            Some(entity) if one.absence != Absence::Lost => {
                let species = self.species_key(entity);
                self.tell_player(true, "companion-back", &[("species", species)]);
            }
            Some(_) => {}
            None => self.companions.away.push(one),
        }
    }

    /// Those too far behind, or apart for too long, are on their way back.
    fn lose_far_ones(&mut self, ready: bool) {
        let Some(owner) = self.owner_place() else {
            return;
        };
        let lost = self.rules.companions.lost;
        let going: Vec<(Entity, f64)> = (self.ecs.mobs.iter())
            .filter(|(_, mob)| mob.rearing.tame && mob.tether.is_none() && mob.rider.is_none())
            .filter(|(_, mob)| mob.rearing.order != Order::Stay && mob.rearing.target.is_none())
            .filter_map(|(entity, _)| {
                let away = self.ecs.bodies.get(entity)?.position.distance(owner);
                (away > APART && self.is_attached(entity)).then_some((entity, away))
            })
            .collect();
        let apart: Vec<Entity> = going.iter().map(|(entity, _)| *entity).collect();
        for (entity, mob) in self.ecs.mobs.iter_mut() {
            mob.rearing.apart = match apart.contains(&entity) {
                true => mob.rearing.apart.saturating_add(1),
                false => 0,
            };
        }
        for (entity, away) in going {
            let stuck = self.rearing(entity).is_some_and(|r| r.apart >= PATIENCE);
            if ready && (away > lost || stuck) {
                self.send_away(entity, Absence::Lost);
            }
        }
    }

    /// Room for its whole body beside the owner, on firm ground, in their sight, where
    /// nothing hurts.
    fn spot_for(&self, mob: &SavedMob, loader: &ColumnLoader) -> Option<DVec3> {
        let species = self.rules.entities.by_identifier(&mob.kind)?;
        let (def, stature) = (species.mob?, species.stature()?);
        let stature = stature.scaled(f64::from(mob.scale.clamp(0.1, 8.0)));
        let owner = self.player_body()?;
        let terrain = WorldTerrain::new(loader, &self.rules, self.border);
        let habitat = match def.movement {
            Movement::Water => Habitat::Water,
            Movement::Land | Movement::Air => Habitat::Ground,
        };
        let mut chance = self.chance(self.player, 21);
        // Behind them first.
        let behind = f64::from(self.look()[0]);
        (0..SPOTS).find_map(|turn| {
            let spread = f64::from(chance.signed()) * std::f64::consts::PI;
            let angle = behind + spread * f64::from(turn + 1) / f64::from(SPOTS);
            let away = RING.0 + (RING.1 - RING.0) * f64::from(chance.unit());
            let aim = owner.position + DVec3::new(angle.sin(), 0.0, angle.cos()) * away;
            let at = self.standing_place(def.movement, stature.height, aim, loader)?;
            let body = Body::of(stature, at);
            let space = Aabb::standing(at, stature.width, stature.height);
            let free = is_free(&space, habitat, &terrain);
            (free && self.shows(loader, owner.eyes(), &body)).then_some(at)
        })
    }

    pub fn saved_companions(&self) -> Vec<(SavedMob, Absence)> {
        (self.companions.away.iter())
            .map(|one| (one.mob.clone(), one.absence))
            .collect()
    }

    pub fn restore_companions(&mut self, saved: Vec<(SavedMob, Absence)>) {
        for (mob, absence) in saved {
            let kind = self.rules.entities.key(&mob.kind);
            let most = kind.map_or(1.0, |kind| self.full_health_away(kind, &mob));
            self.add_away(mob, most, absence);
        }
    }
}
