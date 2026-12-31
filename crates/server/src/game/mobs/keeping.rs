//! Creatures and the columns: one whose column unloads goes to the save (`MobStore`) and
//! comes back with it.

use super::{Game, SCALES, Tack};
use crate::ecs::Entity;
use crate::loader::ColumnLoader;
use crate::save::{SavedMob, SavedValue};
use glam::DVec3;
use strata_core::coords::{BlockPos, ColumnPos, WORLD_HEIGHT};
use strata_core::physics::bounded;
use strata_core::survival::engine;

/// Kept with a creature someone was riding.
const RIDDEN: &str = "ridden";

impl Game {
    /// The creatures awake, by column, as they would be saved.
    pub fn saved_mobs(&self) -> Vec<(ColumnPos, SavedMob)> {
        (self.ecs.mobs.iter())
            .filter_map(|(entity, _)| self.saved_mob(entity))
            .collect()
    }

    pub(in crate::game) fn saved_mob(&self, entity: Entity) -> Option<(ColumnPos, SavedMob)> {
        let (mob, body) = (self.ecs.mobs.get(entity)?, self.ecs.bodies.get(entity)?);
        let mut data = self.rearing_data(mob);
        match mob.rider {
            Some(_) => data.0.insert(engine(RIDDEN), SavedValue::Int(1)),
            None => data.0.remove(&engine(RIDDEN)),
        };
        let saved = SavedMob {
            kind: self.rules.entities.identifier(mob.kind)?.clone(),
            position: body.position.to_array(),
            velocity: body.velocity.to_array(),
            yaw: mob.yaw,
            health: self.ecs.healths.get(entity)?.current,
            age: mob.age,
            scale: mob.scale,
            growing: mob.growing,
            flying: body.flying,
            breathless: mob.breathless,
            effects: self.ecs.effects.get(entity).cloned().unwrap_or_default(),
            data,
        };
        Some((column_of(body.position), saved))
    }

    /// Those whose column is gone wait in the store, but for those that vanish.
    pub(super) fn put_mobs_away(&mut self, loader: &mut ColumnLoader) {
        let gone: Vec<Entity> = (self.ecs.mobs.iter())
            .filter_map(|(entity, _)| {
                let body = self.ecs.bodies.get(entity)?;
                (loader.column(column_of(body.position)).is_none()).then_some(entity)
            })
            .collect();
        for entity in gone {
            self.throw_rider(entity);
            self.part_with_leash(entity);
            if self.leave_for_owner(entity) {
                continue;
            }
            let mob = self.ecs.mobs.get(entity);
            if mob.is_some_and(|mob| self.vanishing(mob).is_none())
                && let Some((column, saved)) = self.saved_mob(entity)
            {
                loader.mobs.put(column, saved);
                if let Some(mob) = self.ecs.mobs.get_mut(entity) {
                    mob.tether = None;
                    mob.tack = Tack::default();
                }
            }
            self.remove_mob(entity);
        }
    }

    pub(in crate::game) fn wake_column_mobs(&mut self, loader: &mut ColumnLoader, pos: ColumnPos) {
        let entities = &self.rules.entities;
        let known = |name: &_| {
            let species = entities.by_identifier(name);
            species.is_some_and(|species| species.mob.is_some())
        };
        for saved in loader.mobs.take(pos, known) {
            if self.wake_mob(&saved).is_none() {
                tracing::warn!(?saved, "creature that cannot live here kept aside");
                loader.mobs.put(pos, saved);
            }
        }
    }

    pub(in crate::game) fn wake_mob(&mut self, saved: &SavedMob) -> Option<Entity> {
        let kind = self.rules.entities.key(&saved.kind)?;
        // A flyer may have left by the top.
        let [x, y, z] = saved.position;
        let position = DVec3::new(x, y.clamp(0.0, f64::from(WORLD_HEIGHT) - 1.0), z);
        let usable = self.in_world(position) && saved.yaw.is_finite() && !saved.health.is_nan();
        let entity = usable.then(|| self.add_mob(kind, position, saved.yaw))??;
        if saved.scale.is_finite() {
            self.set_scale(entity, saved.scale.clamp(SCALES.0, SCALES.1));
        }
        if let Some(scale) = saved.growing {
            self.resize_mob(entity, scale);
        }
        if let Some(body) = self.ecs.bodies.get_mut(entity) {
            body.velocity = bounded(DVec3::from_array(saved.velocity));
            body.flying = saved.flying;
        }
        if let Some(mob) = self.ecs.mobs.get_mut(entity) {
            mob.age = saved.age;
            mob.breathless = saved.breathless;
            mob.data = saved.data.clone();
            mob.sated_until = match saved.data.0.get(&engine("sated_until")) {
                Some(SavedValue::Int(age)) => u32::try_from(*age).unwrap_or(0),
                _ => 0,
            };
        }
        let tether = self.tether_from(&saved.data);
        let tack = self.tack_from(&saved.data);
        let helmet = self.helmet_from(&saved.data);
        let rearing = (self.ecs.mobs.get(entity)).map(|mob| self.rearing_from(mob, mob.rearing));
        if let Some((mob, rearing)) = self.ecs.mobs.get_mut(entity).zip(rearing) {
            mob.rearing = rearing;
            mob.tether = tether;
            mob.tack = tack;
            mob.helmet = helmet;
        }
        self.settle_tack(entity);
        self.fit_health(entity);
        if let Some(health) = self.ecs.healths.get_mut(entity) {
            health.current = saved.health.clamp(0.0, health.max);
        }
        self.ecs.effects.insert(entity, saved.effects.clone());
        if (saved.data.0).contains_key(&engine(RIDDEN)) {
            self.ride_again(entity);
        }
        Some(entity)
    }
}

pub(super) fn column_of(position: DVec3) -> ColumnPos {
    let cell = position.floor().as_ivec3();
    BlockPos::new(cell.x, cell.y, cell.z).column()
}
