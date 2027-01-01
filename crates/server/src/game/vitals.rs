//! The survival gauges each tick: effort and time wear the needs down, the needs heal or
//! hurt, effects pulse, and the world around hurts (falls, drowning, lava, fire, a head
//! in a block). Creative: nothing goes down and nothing hurts.

use super::Game;
use super::terrain::WorldTerrain;
use crate::ecs::Entity;
use crate::loader::ColumnLoader;
use glam::DVec3;
use strata_core::coords::BlockPos;
use strata_core::physics::{Aabb, Terrain, is_under};
use strata_core::survival::{
    Contact, EffectPulse, Exertion, Health, NeedHarm, Needs, NeedsContext, StatusEffects,
    SurvivalOptions, engine, fall_damage,
};
use strata_core::worn::WornStat;

/// What the body is in this tick.
#[derive(Debug, Default)]
pub(super) struct Surroundings {
    /// The eyes are in water (or another liquid that does not burn).
    pub(super) underwater: bool,
    /// Some of the body is in such a liquid (puts out burning).
    pub(super) wet: bool,
    /// The eyes are inside a solid block.
    buried: bool,
    /// What the blocks touched do, the strongest of each kind of damage.
    contacts: Vec<Contact>,
}

impl Surroundings {
    /// A block it touches hurts.
    pub(super) fn is_harmed(&self) -> bool {
        !self.contacts.is_empty()
    }

    pub(super) fn is_harmless(&self) -> bool {
        !(self.underwater || self.wet || self.buried) && self.contacts.is_empty()
    }
}

impl Game {
    /// World options: which needs count and how fast.
    pub fn set_survival_options(&mut self, options: SurvivalOptions) {
        self.survival_options = options;
    }

    /// The world's spawn point: where players start, and come back without a bed.
    pub fn set_spawn(&mut self, spawn: DVec3) {
        self.spawn = spawn;
        self.landmarks_stale = true;
    }

    /// The dimension the spawn point stands in: elsewhere, the compass cannot find it.
    pub fn set_spawn_dimension(&mut self, dimension: strata_core::id::Identifier) {
        self.spawn_dimension = Some(dimension);
        self.landmarks_stale = true;
    }

    /// Gives the player full gauges (a new character, or one from an older world).
    pub(super) fn fresh_vitals(&mut self) {
        let rules = &self.rules.survival.rules;
        let max = rules.health.max;
        let needs = Needs::full(rules);
        self.ecs.healths.insert(self.player, Health::full(max));
        self.ecs.needs.insert(self.player, needs);
        self.ecs
            .effects
            .insert(self.player, StatusEffects::default());
        self.fresh_temperature(self.player);
    }

    pub(super) fn vitals_tick(&mut self, loader: &ColumnLoader) {
        // Players only: dummies and creatures have their own (`dummy`, `mobs`).
        let living: Vec<Entity> = self.ecs.needs.iter().map(|(e, _)| e).collect();
        for entity in living {
            let (effort, fallen) = self.take_effort(entity);
            if self.is_invulnerable_entity(entity) || (entity == self.player && self.is_dead()) {
                continue;
            }
            let around = self.surroundings(entity, loader);
            self.temperature_tick(entity, (around.wet, around.underwater), loader);
            self.needs_tick(entity, &around, &effort);
            self.effects_tick(entity, around.wet);
            let fall = fall_damage(fallen, &self.rules.survival.rules.fall);
            self.hazards_tick(entity, &around, fall);
        }
        if !self.mode().invulnerable() {
            self.feed_from_bags();
        }
        self.use_tick();
        self.refresh_sprint();
        self.send_vitals();
    }

    /// The effort counted since the last tick, and the last fall, spent now.
    fn take_effort(&mut self, entity: Entity) -> (Exertion, f64) {
        self.ecs
            .controls
            .get_mut(entity)
            .map_or((Exertion::default(), 0.0), |control| {
                let effort = std::mem::take(&mut control.exertion);
                (effort, std::mem::take(&mut control.fallen))
            })
    }

    /// Health follows what is worn; a body with needs (a player) wears them down.
    fn needs_tick(&mut self, entity: Entity, around: &Surroundings, effort: &Exertion) {
        let equipment = self.worn_by(entity);
        let worn = |stat| equipment.as_ref().map_or(0.0, |e| e.stats.get(stat));
        let rules = &self.rules.survival.rules;
        let context = NeedsContext {
            options: self.survival_options,
            underwater: around.underwater,
            extra_breath: worn(WornStat::Breath),
            stamina_burden: equipment.as_ref().map_or(0.0, |e| e.stats.burden.stamina),
            strain: self.temperature_strain(entity),
        };
        let Some(health) = self.ecs.healths.get_mut(entity) else {
            return;
        };
        health.set_max(rules.health.max + worn(WornStat::MaxHealth));
        health.tick();
        let Some(needs) = self.ecs.needs.get_mut(entity) else {
            return;
        };
        needs.exert(effort, rules, &context);
        let harm = needs.tick(health, rules, &context);
        for (kind, amount) in harm {
            let kind = match kind {
                NeedHarm::Starvation => "starvation",
                NeedHarm::Dehydration => "dehydration",
                NeedHarm::Drowning => "drowning",
            };
            self.hurt(entity, &engine(kind), amount);
        }
    }

    pub(super) fn effects_tick(&mut self, entity: Entity, wet: bool) {
        let defs = &self.rules.survival.effects;
        let Some(effects) = self.ecs.effects.get_mut(entity) else {
            return;
        };
        for pulse in effects.tick(defs, wet) {
            match pulse {
                EffectPulse::Heal(amount) => {
                    let health = self.ecs.healths.get_mut(entity);
                    if let Some(health) = health.filter(|health| !health.is_dead()) {
                        health.heal(amount);
                    }
                }
                EffectPulse::Damage { kind, amount } => {
                    self.hurt(entity, &kind, amount);
                    self.note_burnt(entity, &kind);
                }
            }
        }
    }

    /// The damage of a fall, a head in a block, and the blocks touched, each at its own
    /// pace.
    pub(super) fn hazards_tick(&mut self, entity: Entity, around: &Surroundings, fall: f32) {
        let rules = &self.rules.survival.rules;
        let suffocation = rules.suffocation_damage;
        let every = u64::from(rules.suffocation_every);
        let (void_below, void_damage) = (rules.void_below, rules.void_damage);
        if fall > 0.0 && self.survival_options.fall_damage {
            self.hurt(entity, &engine("fall"), fall);
        }
        let below = self.ecs.bodies.get(entity).map_or(0.0, |b| b.position.y);
        if below < void_below {
            self.hurt(entity, &engine("void"), void_damage);
        }
        if around.buried && self.tick.is_multiple_of(every) {
            self.hurt(entity, &engine("suffocation"), suffocation);
        }
        for contact in &around.contacts {
            if !self.tick.is_multiple_of(u64::from(contact.every.max(1))) {
                continue;
            }
            self.hurt(entity, &contact.damage, contact.amount);
            if let (Some(grant), Some(effects)) =
                (&contact.effect, self.ecs.effects.get_mut(entity))
            {
                effects.give(grant);
                self.note_lit(entity, grant);
            }
        }
    }

    /// Water at the eyes and around the body, a block at the eyes, the blocks touched.
    pub(super) fn surroundings(&self, entity: Entity, loader: &ColumnLoader) -> Surroundings {
        let Some(body) = self.ecs.bodies.get(entity).copied() else {
            return Surroundings::default();
        };
        let terrain = WorldTerrain::new(loader, &self.rules, self.border);
        let survival = &self.rules.survival;
        let calm = |pos: BlockPos| {
            let block = loader.block(pos)?;
            let cell = terrain.liquid(pos.x, pos.y, pos.z)?;
            survival.contact(block).is_none().then_some(cell)
        };
        let eyes = body.eyes();
        let eye_cell = cell_of(eyes);
        // The player breathes in the hollow at the top of each block of water; creatures
        // are under it as their physics says.
        let covered = self.ecs.mobs.get(entity).is_some() && is_under(eyes, &terrain);
        let underwater = calm(eye_cell)
            .is_some_and(|cell| covered || eyes.y < f64::from(eye_cell.y) + cell.surface);
        let mut around = Surroundings {
            underwater,
            buried: (terrain.shape(eye_cell.x, eye_cell.y, eye_cell.z))
                .contains((eyes - eyes.floor()).to_array())
                && loader.block(eye_cell).is_some(),
            ..Surroundings::default()
        };
        for pos in touched_cells(body.aabb()) {
            around.wet |= calm(pos).is_some();
            let contact = loader.block(pos).and_then(|block| survival.contact(block));
            if let Some(contact) = contact {
                strongest(&mut around.contacts, contact);
            }
        }
        around
    }
}

fn cell_of(point: DVec3) -> BlockPos {
    BlockPos::new(
        point.x.floor() as i32,
        point.y.floor() as i32,
        point.z.floor() as i32,
    )
}

/// The cells a body's box overlaps, a little inside its faces (standing on lava does
/// not count as being in it, the block under the feet aside).
fn touched_cells(space: Aabb) -> impl Iterator<Item = BlockPos> {
    let (min, max) = (cell_of(space.min + 0.001), cell_of(space.max - 0.001));
    (min.x..=max.x).flat_map(move |x| {
        (min.y..=max.y).flat_map(move |y| (min.z..=max.z).map(move |z| BlockPos::new(x, y, z)))
    })
}

/// Keeps one contact per kind of damage: the strongest.
fn strongest(contacts: &mut Vec<Contact>, contact: &Contact) {
    match contacts.iter_mut().find(|c| c.damage == contact.damage) {
        Some(known)
            if known.amount * f32::from(contact.every)
                < contact.amount * f32::from(known.every) =>
        {
            *known = contact.clone();
        }
        Some(_) => {}
        None => contacts.push(contact.clone()),
    }
}
