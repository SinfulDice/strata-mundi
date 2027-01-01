//! What the world and the blows do to creatures, by the same rules as the player, and
//! their death.

use super::Game;
use crate::ecs::{Entity, Peril};
use crate::game::vitals::Surroundings;
use crate::loader::ColumnLoader;
use glam::DVec3;
use strata_core::advancement::Event;
use strata_core::content::{Breathes, MobDef};
use strata_core::physics::{Aabb, TICK};
use strata_core::rng::Rng;
use strata_core::survival::{Health, engine, fall_damage};
use strata_protocol::{EntityAction, ServerMessage};

/// A creature dying this many ticks after a blow of the player was killed by them.
pub(super) const CREDIT: u64 = 100;
/// Ticks of breath back per tick.
const RECOVERY: u32 = 5;

impl Game {
    pub(super) fn mobs_life(&mut self, loader: &ColumnLoader) {
        // A blow kills at once; what a save says dead goes too, even asleep.
        let dead: Vec<Entity> = (self.ecs.mobs.iter())
            .map(|(entity, _)| entity)
            .filter(|entity| self.ecs.healths.get(*entity).is_some_and(Health::is_dead))
            .collect();
        for entity in dead {
            self.settle_mob(entity);
        }
        let awake: Vec<(Entity, f64, bool)> = (self.ecs.mobs.iter_mut())
            .filter(|(_, mob)| mob.awake)
            .map(|(entity, mob)| {
                mob.age = mob.age.saturating_add(1);
                let fallen = std::mem::take(&mut mob.fallen);
                (entity, fallen, mob.dormant && mob.harmless)
            })
            .collect();
        for (entity, fallen, same) in awake {
            let Some(def) = self.mob_def(entity) else {
                continue;
            };
            if let Some(health) = self.ecs.healths.get_mut(entity) {
                health.tick();
            }
            // At rest where nothing hurts: nothing does.
            let around = match same {
                true => Surroundings::default(),
                false => self.surroundings(entity, loader),
            };
            if let Some(mob) = self.ecs.mobs.get_mut(entity) {
                mob.harmless = around.is_harmless() && def.breathes != Breathes::Water;
            }
            self.settle_at_home(entity, around.wet, loader);
            self.mob_breath(entity, &def, &around);
            let peril = self.peril_of(entity, &def, &around);
            if let Some(mob) = self.ecs.mobs.get_mut(entity) {
                mob.peril = peril;
            }
            self.sun_tick(entity, &def, around.wet, loader);
            self.effects_tick(entity, around.wet);
            let fall = fall_damage(fallen, &self.rules.survival.rules.fall) * def.fall_damage;
            self.hazards_tick(entity, &around, fall);
            self.settle_mob(entity);
        }
    }

    fn peril_of(&self, entity: Entity, def: &MobDef, around: &Surroundings) -> Option<Peril> {
        if around.is_harmed() {
            return Some(Peril::Burnt);
        }
        if self.is_burning(entity) {
            return Some(Peril::OnFire);
        }
        let breathless = self.ecs.mobs.get(entity)?.breathless;
        (breathless > def.breath_ticks() / 2).then_some(Peril::Breathless)
    }

    pub(super) fn is_burning(&self, entity: Entity) -> bool {
        let defs = &self.rules.survival.effects;
        self.ecs.effects.get(entity).is_some_and(|effects| {
            (defs.iter()).any(|(id, def)| def.ends_in_water && effects.has(id))
        })
    }

    /// Its death, if it has no health left.
    pub(in crate::game) fn settle_mob(&mut self, entity: Entity) {
        if (self.ecs.healths.get(entity)).is_some_and(Health::is_dead)
            && let Some(def) = self.mob_def(entity)
        {
            self.mob_dies(entity, &def);
        }
    }

    pub(in crate::game) fn mob_def(&self, entity: Entity) -> Option<MobDef> {
        self.rules.mob(self.ecs.mobs.get(entity)?.kind).copied()
    }

    /// Air or water runs out: drowning, or suffocating out of the water.
    fn mob_breath(&mut self, entity: Entity, def: &MobDef, around: &Surroundings) {
        let (breathing, harm) = match def.breathes {
            Breathes::Air => (!around.underwater, "drowning"),
            Breathes::Water => (around.wet, "suffocation"),
            Breathes::Anything => return,
        };
        let Some(mob) = self.ecs.mobs.get_mut(entity) else {
            return;
        };
        if breathing {
            mob.breathless = mob.breathless.saturating_sub(RECOVERY);
            return;
        }
        let breath = def.breath_ticks();
        let rules = &self.rules.survival.rules.breath;
        mob.breathless =
            (mob.breathless.saturating_add(1)).min(breath + u32::from(rules.drown_every.max(1)));
        if mob.breathless >= breath + u32::from(rules.drown_every.max(1)) {
            mob.breathless = breath;
            let damage = rules.drown_damage;
            self.hurt(entity, &engine(harm), damage);
        }
    }

    /// Its end is shown, then it is gone but for what it leaves; the player who killed it
    /// gains experience.
    fn mob_dies(&mut self, entity: Entity, def: &MobDef) {
        if self.faints(entity) {
            return;
        }
        let (Some(mob), Some(body)) = (self.ecs.mobs.get(entity), self.ecs.bodies.get(entity))
        else {
            return;
        };
        let (kind, struck) = (mob.kind, mob.struck);
        let middle = body.position + DVec3::Y * (body.stature.height / 2.0);
        let mut remains = self.remains_of(entity);
        remains.extend(self.severed_head(entity));
        self.note_sunburnt(entity);
        self.mob_acted(entity, EntityAction::Die);
        self.remove_mob(entity);
        self.spill(remains, middle);
        if struck.is_none_or(|tick| self.tick.saturating_sub(tick) > CREDIT) {
            return;
        }
        let (least, most) = def.xp;
        let roll = Rng::new(self.loot_seed ^ self.tick ^ entity.to_bits()).next_u64();
        let points = least + (roll % (u64::from(most - least) + 1)) as u32;
        self.spawn_xp(points, middle);
        self.count("mob_kills", 1);
        self.progress(Event::Defeated(kind));
    }

    /// Tells the client, if it knows of this creature.
    pub(in crate::game) fn mob_acted(&mut self, entity: Entity, action: EntityAction) {
        if (self.ecs.mobs.get(entity)).is_some_and(|mob| mob.shown.is_some()) {
            let id = entity.net();
            self.messages
                .push(ServerMessage::EntityActed { id, action });
        }
    }

    pub(in crate::game) fn mob_box(&self, entity: Entity) -> Option<Aabb> {
        self.ecs.mobs.get(entity)?;
        Some(self.ecs.bodies.get(entity)?.aabb())
    }

    /// The share of the pushes a creature ignores.
    pub(in crate::game) fn mob_resistance(&self, entity: Entity) -> Option<f64> {
        Some(self.mob_def(entity)?.knockback_resistance)
    }

    /// A blow of the player that hurt; `push` in blocks per tick.
    pub(in crate::game) fn mob_struck(&mut self, entity: Entity, push: DVec3) {
        let (tick, push) = (self.tick, push * self.lightness(entity));
        let (Some(mob), Some(body)) = (
            self.ecs.mobs.get_mut(entity),
            self.ecs.bodies.get_mut(entity),
        ) else {
            return;
        };
        mob.struck = Some(tick);
        mob.beheading = 0.0;
        if push != DVec3::ZERO {
            body.velocity += push / TICK;
            body.on_ground = false;
        }
    }
}
